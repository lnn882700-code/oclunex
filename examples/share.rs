use oclunex::{Policy, Report};
fn main() {
    let error = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "PRIVATE");
    println!(
        "{}",
        Report::io_error(&error).restrict(Policy::MINIMAL).json()
    );
}
