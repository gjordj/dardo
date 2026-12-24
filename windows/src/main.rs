fn main() {
    #[cfg(windows)]
    dardo_windows::win::terminal::remember();
    dardo_console::runner::main(&dardo_windows::WINDOWS)
}
