fn main() {
    println!("cargo:rerun-if-changed=bindings/lld_binding.cpp");

    cc::Build::new()
        .cpp(true)
        .file("bindings/lld_binding.cpp")
        .include("/opt/llvm-project/llvm/include")
        .include("/opt/llvm-project/llvm/build/include")
        .include("/opt/llvm-project/lld/include")
        .compile("wrapper");

    // LLD/LLVM static libs
    println!("cargo:rustc-link-search=native=/usr/local/lld-static/lib");
    println!("cargo:rustc-link-lib=static=lldELF");
    println!("cargo:rustc-link-lib=static=lldCommon");
    println!("cargo:rustc-link-lib=static=LLVMSupport");
    println!("cargo:rustc-link-lib=static=LLVMOption");
    println!("cargo:rustc-link-lib=static=LLVMDemangle");

    println!("cargo:rustc-link-lib=z");
    println!("cargo:rustc-link-lib=zstd");

    println!("cargo:rustc-link-lib=stdc++");
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rustc-link-lib=dl");
    println!("cargo:rustc-link-lib=m");
}
