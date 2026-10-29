use std::{fs, path::Path};

fn watch_tree(dir: &Path) {
    println!("cargo:rerun-if-changed={}", dir.display());
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                watch_tree(&path);
            } else {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
}

#[allow(clippy::needless_doctest_main)]
fn main() {
    println!("cargo:rerun-if-env-changed=TAILWIND_PATH");
    println!("cargo:rerun-if-changed=styles.css");
    watch_tree(Path::new("src"));

    topcoat::tailwind::BuildConfig::new()
        .executable_env("TAILWIND_PATH")
        .input("styles.css")
        .render()
        .unwrap();

    topcoat::icon::iconify::BuildConfig::new()
        .icon_set("lucide")
        .stage()
        .unwrap();
}
