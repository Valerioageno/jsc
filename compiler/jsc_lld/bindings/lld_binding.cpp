#include "lld/Common/Driver.h"
LLD_HAS_DRIVER(elf)
#include "llvm/Support/raw_ostream.h"

extern "C" int jsc_lld_link(int argc, const char **argv) {
  // This requires LLVM headers and the correct libraries linked!
  return lld::elf::link({argv, argv + argc}, llvm::outs(), llvm::errs(), false,
                        false)
             ? 0
             : 1;
}
