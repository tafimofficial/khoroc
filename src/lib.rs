pub mod anim;
pub mod bridge;
pub mod icons;
pub mod model;
pub mod storage;
pub mod text_bn;
pub mod theme;
pub mod ui;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    // Store the REAL MainActivity global ref (android-activity 0.6 puts Application in ndk_context!)
    bridge::init_android(app.vm_as_ptr(), app.activity_as_ptr());

    let data_dir = app
        .internal_data_path()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(bridge::keep_data_dir);
    let storage = storage::Storage::new(data_dir);

    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(app);
    options.renderer = eframe::Renderer::Glow;
    options.vsync = true;

    let _ = eframe::run_native(
        "Khoroch",
        options,
        Box::new(move |cc| Ok(Box::new(ui::KhorochApp::new(cc, storage)))),
    );
}
