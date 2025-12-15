fn main() {
    //Windows
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winres::WindowsResource::new();
        res.set_icon("resources/SoC_Calculator.ico");
        res.compile().unwrap();
    }
}