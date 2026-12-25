# FasoHub Image for Laravel Rust (`fasohub-image`)

> Manipulation, redimensionnement, filtres, filigrane et encodage WebP/JPEG/PNG/GIF pour **Laravel Rust** — port idiomatique, `#![forbid(unsafe_code)]`, de `intervention/image`.

[![Priorité](https://img.shields.io/badge/priorit%C3%A9-P1-blue)](https://github.com/FasoHub/ecosystem)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-green.svg)](LICENSE)

## Fonctionnalités

- **Protection anti-bombes de décompression** : vérification `Limits` (`max_bytes`, `max_width`, `max_height`, `max_pixels`) avant décodage complet + limites natives du décodeur.
- **Redimensionnement fluide** : `resize`, `scale`, `scale_down`, `cover`, `contain`.
- **Géométrie & filtres** : `crop`, `rotate90/180/270`, `flip_horizontal`, `flip_vertical`, `grayscale`, `invert`, `brightness`, `blur`.
- **Filigrane (`place`)** : 9 ancres + opacité Porter-Duff `source-over`.
- **Encodage pur Rust** : `PNG`, `JPEG`, `GIF`, **`WebP`** et `to_data_uri()`.

- Dépôt Go frère : [`FasoHub/image-go`](https://github.com/FasoHub/image-go)
- Roadmap globale : [`FasoHub/ecosystem`](https://github.com/FasoHub/ecosystem)
- Suivi de parité : [`docs/parity.md`](docs/parity.md)

## Installation

```bash
cargo add fasohub-image
```

## Exemple rapide

```rust
use fasohub_image::{Format, ImageManager};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mgr = ImageManager::default();
    let mut thumb = mgr
        .create(800, 600, [30, 90, 180, 255])?
        .cover(256, 256)?
        .grayscale();

    let webp = thumb.encode(Format::WebP, 85)?;
    println!("WebP bytes: {}", webp.data.len());
    Ok(())
}
```

## Développement local

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Licence

Distribué sous licence [MIT](LICENSE).
