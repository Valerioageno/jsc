# JSC - Architecture

- [[#Overview|Overview]]
	- [[#Overview#ECMAScript Compatibility|ECMAScript Compatibility]]
- [[#Compiler|Compiler]]
	- [[#Compiler#Parsing and ModuleGraph|Parsing and ModuleGraph]]
		- [[#Parsing and ModuleGraph#Standard Library and Prelude|Standard Library and Prelude]]
	- [[#Compiler#Static Analysis|Static Analysis]]
		- [[#Static Analysis#SymbolTable|SymbolTable]]
	- [[#Compiler#IR Generation|IR Generation]]
		- [[#IR Generation#Example|Example]]
	- [[#Compiler#LLVM Codegen|LLVM Codegen]]
	- [[#Compiler#Linker|Linker]]
- [[#Runtime|Runtime]]
	- [[#Runtime#ABI|ABI]]
	- [[#Runtime#OS Bindings|OS Bindings]]
	- [[#Runtime#Memory Allocator|Memory Allocator]]
	- [[#Runtime#Garbage Collector|Garbage Collector]]

## Overview

`jsc` is split into 2 main domains:

- The compiler: Process that translates the JavaScript source into machine code
- The runtime: Machine code level functions that are linked to the compiled code

The two are available under the `/compiler` and `/runtime` folders.

### ECMAScript Compatibility

The whole project runs (a subset of) the official ECMAScript [test262](https://github.com/tc39/test262) test suite as e2e test to ensure features compatibility.

## Compiler

This component takes the user code and translates it into machine code. It's split into a bunch of components but they are mainly:

1. The CLI
2. The compilation pipeline

The compilation pipeline at the high level is:

1. SWC parser -> ModuleGraph
2. ModuleGraph -> StaticAnalyzer
3. StaticAnalyzer -> SymbolTable
4. ModuleGraph + SymbolTable -> IR
5. IR -> LLVMCodegen
6. LLVMCodegen -> Executable

### Parsing and ModuleGraph

The first compilation phase is taking the user source and translating it into a structured data structure. The `ModuleGraph` iterates on every JS module and returns an `ordered` list of ASTs. The modules have to be sorted so that every module referenced in another module, is available during `StaticAnalysis` before the module itself. This is done in the `ModuleGraph::sort()` method.

> Note: Module is a recurring name in this compiler, but it can mean different things according to the place it's used. In the `ModuleGraph` it means a JS/TS module, in IR generation/LLVM a Module is an entire source code (for now only the user defined source, in the future also npm packages will be separate modules).

#### Standard Library and Prelude

The `ModuleGraph` holds the definition of the standard library and prelude modules.

See in [[#Runtime|Runtime]] how a Typescript source can access FFI.

> At the current state, all the functions in the standard library and prelude are just proxy to runtime defined functions (i.e. `console_log`). Later the runtime will expose just the building blocks so that the actual implementation will be written in Typescript. This will enable LLVM optimizations (ie function inlining).
### Static Analysis

This phase takes the `ModuleGraph` and validates the source code. If valid it produces the `SymbolTable` that will be used later by the `IrGenerator` otherwise it stops the compilation.

> So far only few relationships are mapped to correctly resolve the symbols at IR build. A better long term solution would involve mapping the ES modules into structs that hold the "export" relationships.
> Furthermore, a very simple `symbol not used` logic is implemented, but a better approach would be to walk all the unused symbols back to see if also the symbols used there are eventually unused as well. This would improve the quality of the generated IR.

#### SymbolTable

This data structure is the way the compiler shares information between the Static Analysis and the IR generation phases.

> The existing `SymbolTable` is quite hacky, a more long term solution would be to better map the symbols relationships to allow simpler reads and updates of the table itself.

### IR Generation

The IR generation is the codegen phase right before the LLVM codegen. It serves to structure the code in a way that the LLVM codegen can ignore all the build details and focus solely on translating the IR instruction into LLVM instructions.

This IR is meant to be as low level as possible. In case we need optimization passes before the LLVM codegen, we need to create more IRs before the existing one.

Right now the IR is built from the [SWC](https://swc.rs/) AST and the `SymbolTable`.

#### Example
```ts
// Example index.ts

// Declaring a function means that the actual function will
// be externally linked  
declare function printNumber(value: number): void;

const x: boolean = true;

if (x) {
    printNumber(10)
} else {
    printNumber(0)
}
```

```yml
# example IR
module program

global x: jsvalue = true

declare function printNumber(value: jsvalue): void

# main() is the program entrypoint 
define function main(): void
	block entry:
        local tmp0: bool = convert global x 

        branch local tmp0, block if.then, block if.else

    block if.then:
        call function printNumber(10.0): void
        jump block if.end

    block if.else:
	    call function printNumber(0.0): void
        jump block if.end

    block if.end:
        return void
```

For more examples, check the tests folder in [jsc_ir](https://github.com/Valerioageno/jsc/tree/main/compiler/jsc_ir/tests)

### LLVM Codegen

This components takes the IR as input and then it:

1. Builds the LLVM IR
2. Runs the LLVM optimization passes
3. Turns the LLVM IR into the object file

> Right now, the emitted LLVM IR output is not efficient (this has nothing to do with the LLVM optimization passes). A project long term goal is to (but not limited to) improve the way we call instructions in the LLVM IR, in order to avoid redundant call and avoid waste (the [jsc_llvm_codegen](https://github.com/Valerioageno/jsc/tree/main/compiler/jsc_llvm_codegen/tests) test folder has plenty of examples of inefficient generated IR).
### Linker

As linker `jsc` uses [LLD](https://lld.llvm.org/), at this stage the linking phase is very hacky and poorly optimized.

> Currently the linking phase depends on:
> 1. The file system for building the object files to link
> 2. The rustc object and archive files to build the correct source

Furthermore, the current executable generation is only available for the `x86` environment available in the Development/CI docker image.

This component is the bottleneck for making the compiler actually working on non-development environments.

## Runtime

 The runtime is the compiled machine code that is shipped alongside every program built with `jsc`. It includes all the low level bindings for interacting with the operating system (so far only a basic `io` is implemented) as well as the `Memory allocator` and the `Garbage collector`.

In order to access the functions defined in the runtime from the TS source we can simply avoid to mangle them and refer to them as `declare function ..`

For example to access the following runtime function:

```rust
#[unsafe(no_mangle)]
pub extern "C" fn do_nothing() -> ! {}
```

We can access it in the TS source with:

```ts
declare function do_nothing(): void
```

### ABI

Right now the ABI consists solely on the `JsValue` which is the `NanBoxed` representation of any* JS values. This allows the compiler to store as `double` every type (GC pointer, Number, Boolean).

More detailed information about it can be found [here](https://github.com/Valerioageno/jsc/blob/main/compiler/jsc_abi/src/js_value.rs).

\*some types have a better lowering (ie `void`). A project goal is to optimize the types to reduce the memory footprint and the heap usage.

### OS Bindings

The runtime holds its own bindings for the operating systems so that the rest of the runtime  does not need to care of the underlying platform/architecture. For the OS system calls the runtime is currently using `libc`.

> Currently only POSIX/x86-64 is supported

### Memory Allocator

At the current stage the memory allocator is a simple Free List (first-fit) allocator.

> Deallocation and more complex allocation strategies are not currently implemented.

### Garbage Collector

The project target is a Mark&Sweep GC.

⚠️ The Garbage Collector is currently under development. The existing code is only meant to support the code compilation phase. Pointers are just allocated and never marked/traced/collected.

