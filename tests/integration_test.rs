use fasohub_image::{info, Format, ImageError, ImageManager, Limits, Position};
use std::io::Cursor;

#[test]
fn exposes_public_package_info() {
    let meta = info();
    assert_eq!(meta.name, "fasohub-image");
    assert_eq!(meta.target, "laravel-rust");
    assert_eq!(meta.php_reference, "intervention/image");
}

#[test]
fn create_encode_and_decode_all_formats_including_webp() {
    let mgr = ImageManager::default();
    let img = mgr
        .create(64, 32, [220, 40, 60, 255])
        .expect("create canvas");
    assert_eq!(img.width(), 64);
    assert_eq!(img.height(), 32);

    for fmt in [Format::Png, Format::Jpeg, Format::Gif, Format::WebP] {
        let mut copy = img.clone();
        let encoded = copy.encode(fmt, 85).expect("encode should succeed");
        assert_eq!(encoded.media_type, fmt.media_type());
        assert!(!encoded.data.is_empty());
        assert!(encoded
            .to_data_uri()
            .starts_with(&format!("data:{};base64,", fmt.media_type())));

        let decoded = mgr.read(&encoded.data).expect("round-trip decode");
        assert_eq!(decoded.width(), 64);
        assert_eq!(decoded.height(), 32);
        assert_eq!(decoded.format(), fmt);
    }
}

#[test]
fn enforces_decompression_bomb_limits_before_decode() {
    let mgr = ImageManager::default();
    let mut big = mgr.create(200, 200, [10, 20, 30, 255]).expect("create");
    let png = big.encode(Format::Png, 0).expect("encode png");

    let strict = ImageManager::new(Limits {
        max_bytes: 1 << 20,
        max_width: 500,
        max_height: 500,
        max_pixels: 10_000,
    });
    assert!(matches!(
        strict.read(&png.data),
        Err(ImageError::LimitExceeded(_))
    ));

    let tiny_stream = ImageManager::new(Limits {
        max_bytes: 16,
        max_width: 500,
        max_height: 500,
        max_pixels: 1_000_000,
    });
    assert!(matches!(
        tiny_stream.read_reader(Cursor::new(&png.data)),
        Err(ImageError::LimitExceeded(_))
    ));
}

#[test]
fn transforms_geometry_filters_and_watermark() {
    let mgr = ImageManager::default();
    let base = mgr
        .create(200, 100, [200, 100, 50, 255])
        .expect("create base");

    let scaled = base
        .clone()
        .scale(Some(100), None)
        .expect("scale width-only");
    assert_eq!((scaled.width(), scaled.height()), (100, 50));

    let not_upscaled = base
        .clone()
        .scale_down(Some(400), Some(400))
        .expect("scale_down");
    assert_eq!((not_upscaled.width(), not_upscaled.height()), (200, 100));

    let covered = base.clone().cover(80, 80).expect("cover");
    assert_eq!((covered.width(), covered.height()), (80, 80));

    let contained = base
        .clone()
        .contain(100, 100, [0, 0, 0, 255])
        .expect("contain");
    assert_eq!((contained.width(), contained.height()), (100, 100));
    assert_eq!(contained.color_at(0, 0), [0, 0, 0, 255]);

    assert!(matches!(
        base.clone().crop(180, 0, 50, 50),
        Err(ImageError::OutOfBounds(_))
    ));

    let r90 = base.clone().rotate90();
    assert_eq!((r90.width(), r90.height()), (100, 200));

    let gs = base.clone().grayscale();
    let gp = gs.color_at(10, 10);
    assert_eq!(gp[0], gp[1]);
    assert_eq!(gp[1], gp[2]);

    let inv = base.clone().invert();
    assert_eq!(inv.color_at(0, 0), [55, 155, 205, 255]);

    let wm = mgr
        .create(10, 10, [255, 255, 255, 255])
        .expect("create watermark");
    let placed = base
        .clone()
        .place(&wm, Position::BottomRight, 2, 2, 0.5)
        .blur(1.0);
    assert!(placed.color_at(192, 92)[0] > 200);
}
