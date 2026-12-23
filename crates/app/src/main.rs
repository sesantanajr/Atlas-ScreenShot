#![windows_subsystem = "windows"]

fn main() {
    atlas_app::proc::close_the_doors();
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let code = match atlas_app::cli::run(&args) {
        Ok(start) => atlas_app::app::run(start),
        Err(code) => code,
    };
    std::process::exit(code);
}
