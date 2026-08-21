use crate::builder::Builder;
use crate::fn_value::FnValue;
use crate::memory_buffer::MemoryBuffer;
use crate::module::Module;
use crate::target_machine::TargetMachine;
use crate::type_::Type;
use crate::value::Value;
use jsc_ast::visit::AstVisitor;
use llvm_sys::error::LLVMGetErrorMessage;
use llvm_sys::prelude::{LLVMTypeRef, LLVMValueRef};
use llvm_sys::target_machine::{LLVMCodeGenFileType, LLVMTargetMachineEmitToMemoryBuffer};

use llvm_sys::transforms::pass_builder::{
    LLVMCreatePassBuilderOptions, LLVMDisposePassBuilderOptions, LLVMRunPasses,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::rc::Rc;

use super::ast_visitor::JS_TRUE_BITS;
use super::symbol_table::{SymbolTable, SymbolTableRef};

pub struct CodeGen<'llvm> {
    pub(super) module: &'llvm Module,
    pub(super) builder: Builder<'llvm>,
    #[allow(dead_code)]
    /// Used for keeping track of symbols in the top scope.
    pub(super) symbol_table: SymbolTableRef,
    pub(super) current_scope: SymbolTableRef,
    /// The nearest enclosing user-defined JS function, if any. `None` while
    /// generating code for the top-level script -- the script's own implicit
    /// LLVM `main` wrapper is intentionally *not* considered a JS function
    /// here, since the top-level scope behaves as the module's global scope
    /// (see `main_function`).
    pub(super) current_function: Option<FnValue<'llvm>>,
    /// The implicit top-level `main` function generated for the whole script.
    /// Used as the block-creation anchor for control flow (`if`, `&&`/`||`)
    /// generated at the top level, where `current_function` is `None`.
    pub(super) main_function: Option<FnValue<'llvm>>,
    /// Tracks the field-scope of an object literal, keyed by the name of the
    /// variable it gets bound to (stable across store/load, unlike a `Value`
    /// reconstructed from a reloaded, NaN-boxed pointer).
    pub(super) object_scopes: HashMap<String, SymbolTableRef>,
    /// Short-lived hand-off: set by `visit_object_lit` right before it exits
    /// its scope, and consumed by whichever caller binds the literal to a name
    /// (e.g. `visit_var_declarator`) to populate `object_scopes`.
    pub(super) last_object_scope: Option<SymbolTableRef>,
}

impl<'llvm> CodeGen<'llvm> {
    /// Create a new `CodeGen` instance with the provided LLVM module.
    pub fn new(module: &'llvm Module) -> Self {
        let builder = Builder::from(module);
        let symbol_table = Rc::new(RefCell::new(SymbolTable::new(None)));

        CodeGen {
            module,
            builder,
            symbol_table: symbol_table.clone(),
            current_scope: symbol_table.clone(),
            current_function: None,
            main_function: None,
            object_scopes: HashMap::new(),
            last_object_scope: None,
        }
    }

    pub fn dump_symbol_table(&self) {
        println!(">>> Dumping Symbol Table:");
        self.symbol_table.borrow().dump("Global");
    }

    /// Enter a new scope and return the old scope.
    pub fn enter_scope(&mut self) -> SymbolTableRef {
        let old_scope = self.current_scope.clone();
        let new_scope = Rc::new(RefCell::new(SymbolTable::new(Some(old_scope.clone()))));

        self.current_scope = new_scope;
        old_scope
    }

    /// Exit the current scope and return to the parent scope.
    pub fn exit_scope(&mut self, current: SymbolTableRef) {
        self.current_scope = current
    }

    /// Print the LLVM IR of the module to stdout.
    pub fn dump_module(&self) {
        self.module.dump();
    }

    /// Print the LLVM IR of the module as a string.
    pub fn print_module(&self) -> String {
        self.module.print()
    }

    /// For now all the functions that are linked to an object
    /// are `function(...args: any[])`
    pub(super) fn callable_fn_type(&self) -> Type<'llvm> {
        let f64_ty = self.module.type_f64();
        let argv_ty = self.module.type_ptr(f64_ty);

        self.module.create_fn_types(
            f64_ty,
            &mut [self.module.type_i32().value_ref(), argv_ty.value_ref()],
        )
    }

    /// Declares and calls an extern/runtime
    /// function, returning the call result.
    pub(super) fn call_extern(
        &mut self,
        name: &CStr,
        ret_type: Type<'llvm>,
        param_types: &mut [LLVMTypeRef],
        args: &mut [LLVMValueRef],
    ) -> Value<'llvm> {
        let fn_type = self.module.create_fn_types(ret_type, param_types);
        let function = self
            .module
            .get_named_function(name)
            .unwrap_or_else(|| self.module.add_fn_declaration(fn_type, name));

        self.builder.fn_call(c"", fn_type, function, args)
    }

    /// Evaluate the truthiness of a NaN-boxed JsValue purely in LLVM IR (no runtime
    /// call), yielding an `i1`. Only numbers and booleans are handled for now:
    /// truthy when it's the boolean `true` tag, or a nonzero/non-NaN number.
    pub(super) fn condition_to(&mut self, value: Value<'llvm>) -> Value<'llvm> {
        let i64_ty = self.module.type_i64();
        let f64_ty = self.module.type_f64();

        let bits = self.builder.bitcast(value, i64_ty);
        let is_true_bool = self.builder.icmp_eq(bits, i64_ty.const_i64(JS_TRUE_BITS));
        let is_truthy_number = self.builder.fcmp_one(value, f64_ty.const_f64(0.0));

        self.builder.or(is_true_bool, is_truthy_number)
    }

    /// Whether code is currently being generated for the top-level script scope
    /// (the module's global scope), as opposed to inside a nested JS function body.
    pub(super) fn is_top_level(&self) -> bool {
        self.current_function.is_none()
    }

    /// The LLVM function new basic blocks should be attached to: the nearest
    /// enclosing JS function, or the implicit top-level `main` wrapper when
    /// generating code at the top level.
    pub(super) fn enclosing_llvm_function(&self) -> FnValue<'llvm> {
        self.current_function
            .or(self.main_function)
            .expect("enclosing_llvm_function called before visit_program set up main")
    }

    /// Resolve a variable's storage pointer by name: first as a local of the
    /// nearest enclosing JS function (if any), then as a module-level global --
    /// since top-level `var` declarations are module globals, this is what lets
    /// a nested function read a free variable declared at the top level.
    pub(super) fn resolve_variable(&self, name: &str) -> Option<Value<'llvm>> {
        if let Some(current_fn) = self.current_function
            && let Some(value) = current_fn.find_value_by_name(name)
        {
            return Some(value);
        }

        let name_c = CString::new(name).ok()?;
        self.module.get_named_global(name_c.as_c_str())
    }

    /// Compile the provided AST program into LLVM IR.
    pub fn compile_ast(&mut self, program: &jsc_ast::Program) {
        self.visit_program(program);
    }

    /// Run the optimization passes on the current module.
    pub fn run_optimization_passes(&self, target: &TargetMachine, opt_level: String) {
        self.module.set_target(target.triple().clone());
        unsafe {
            self.module.set_data_layout(target.data_layout());
            let opts = LLVMCreatePassBuilderOptions();

            // TODO: Apparently without setting `debugify` pass as the first in the pipeline, the passes
            // after `place-safepoints` will fail to load returning a PassManager error.
            // Running `debugify` at every optimization level is a workaround until the issue is resolved.
            let pipeline = match opt_level.as_str() {
                "O2" => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O2>,verify",
                "O3" => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O3>,verify",
                // Default optimization level
                //_ => "debugify,place-safepoints,rewrite-statepoints-for-gc,default<O1>,verify",
                _ => "default<O1>,verify",
            };

            let pipeline = CString::new(pipeline).unwrap();

            let err = LLVMRunPasses(
                self.module.value_ref(),
                pipeline.as_ptr(),
                target.value_ref(),
                opts,
            );
            if !err.is_null() {
                let err_ptr = LLVMGetErrorMessage(err);
                let c_str = CStr::from_ptr(err_ptr);
                let error_message = c_str.to_string_lossy().into_owned();

                eprintln!("Error during optimization passes: {error_message}");
                // Handle the error appropriately, e.g., log it or panic.
            } else {
                println!("Optimization passes completed successfully.");
            }
            LLVMDisposePassBuilderOptions(opts);
        }
    }

    /// Compile the current module to an object file and write it to the provided `buffer`.
    pub fn compile_to_obj(&self, buffer: &mut MemoryBuffer, target: TargetMachine) {
        unsafe {
            let mut err_msg = std::ptr::null_mut();

            let res = LLVMTargetMachineEmitToMemoryBuffer(
                target.value_ref(),
                self.module.value_ref(),
                LLVMCodeGenFileType::LLVMObjectFile,
                &mut err_msg,
                &mut *buffer.value_ref(),
            );
            if res != 0 {
                todo!("Error during compilation to object file");
            }

            println!(">>> Size of object file: {}", buffer.bytes().len());
        }
    }
}
