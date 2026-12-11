//
//  RustApp.swift —— iOS 入口：把控制权交给 Rust 的 ios_main()
//
//  流程：iOS 启动 -> AppDelegate.didFinishLaunchingWithOptions
//        -> 调 Rust 的 ios_main() -> Rust 里创建 UIWindow / 起 winit 事件循环
//
//  注意：ios_main 必须在主线程调用（UIKit / winit 都要求），这里就在主线程。
//

import UIKit

// Rust 侧导出的 C 符号（见 src/ios.rs 里的 #[no_mangle] pub extern "C" fn ios_main）
@_silgen_name("ios_main")
func rust_ios_main() -> Int32

@UIApplicationMain
final class AppDelegate: UIResponder, UIApplicationDelegate {

    var window: UIWindow?

    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {

        // Rust 会自己建 UIWindow 并接管渲染；这里不要提前 setWindow
        let code = rust_ios_main()
        if code != 0 {
            NSLog("[SportsSim] rust_ios_main 返回 \(code)")
        }
        return true
    }

    func applicationDidEnterBackground(_ application: UIApplication) {
        NSLog("[SportsSim] 进入后台")
    }

    func applicationWillEnterForeground(_ application: UIApplication) {
        NSLog("[SportsSim] 回到前台")
    }

    func application(_ application: UIApplication,
                     didFailToRegisterForRemoteNotificationsWithError error: Error) {
        NSLog("[SportsSim] 推送注册失败: \(error.localizedDescription)")
    }
}
