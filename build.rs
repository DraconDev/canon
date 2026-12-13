// On NixOS the GTK pkg-config files list -lz without its store directory.
// Resolve it from the same WebKit runtime that supplies the desktop view.
fn main() {
    let webkit = "/run/current-system/sw/lib/libwebkit2gtk-4.1.so";
    if std::path::Path::new(webkit).exists()
        && let Ok(result) = std::process::Command::new("ldd").arg(webkit).output()
        && let Some(dir) = String::from_utf8_lossy(&result.stdout)
            .lines()
            .find(|line| line.trim_start().starts_with("libz.so.1 => /nix/store/"))
            .and_then(|line| line.split_whitespace().nth(2))
            .and_then(|lib| std::path::Path::new(lib).parent())
    {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
}
