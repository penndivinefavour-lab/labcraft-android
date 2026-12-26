#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "LabCraft Studio",
        options,
        Box::new(|cc| Ok(Box::new(labcraft_app::LabCraftApp::new(cc)))),
    )
}

#[cfg(target_os = "android")]
fn main() {}
