pub fn watchdog() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(15));
        eprintln!("AVar tests timed out after 15 seconds");
        std::process::exit(124);
    });
}
