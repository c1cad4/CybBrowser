use cyb_browser::{BrowserEvent, BrowserRuntime};
fn main() {
    let browser = BrowserRuntime::new();
    let url = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "https://example.org".into());
    browser.navigate(url).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while std::time::Instant::now() < deadline {
        for event in browser.poll() {
            match event {
                BrowserEvent::Document(d) => {
                    println!("{}\n{}", d.title, d.text);
                    return;
                }
                BrowserEvent::Error(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
                _ => {}
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    eprintln!("browser timed out");
    std::process::exit(1);
}
