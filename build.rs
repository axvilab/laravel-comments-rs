// Rebuild when a migration is added, edited, or renamed: `migrations!` reads the folder when
// the crate compiles.
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
