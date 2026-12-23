fn main() {
    // `sqlx::migrate!` doesn't notice new files by itself.
    println!("cargo:rerun-if-changed=migrations");
}
