fn main() {
    // Windows: .exe simgesi ve dosya bilgisi.
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/infernal-till.ico");
        res.set("ProductName", "Infernal Till");
        res.set("FileDescription", "Infernal Till");
        res.set("LegalCopyright", "Alihan Karakuş, GPL-3.0-or-later");
        res.compile().expect("Windows kaynakları derlenemedi");
    }
    println!("cargo:rerun-if-changed=packaging/infernal-till.ico");
}
