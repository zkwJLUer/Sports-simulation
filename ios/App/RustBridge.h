//
//  RustBridge.h —— Swift / Objective-C 与 Rust 静态库之间的桥接头
//  Xcode 的 SWIFT_OBJC_BRIDGING_HEADER 指向本文件
//

#ifndef RustBridge_h
#define RustBridge_h

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Rust 侧入口（src/ios_entry.rs: #[no_mangle] pub extern "C" fn ios_main() -> c_int）
int32_t ios_main(void);

#ifdef __cplusplus
}
#endif

#endif /* RustBridge_h */
