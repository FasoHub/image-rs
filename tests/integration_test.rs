use fasohub_image::info;

#[test]
fn exposes_public_package_info() {
    let meta = info();
    assert_eq!(meta.name, "fasohub-image");
    assert_eq!(meta.target, "laravel-rust");
}
