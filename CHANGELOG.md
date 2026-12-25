# Changelog

Toutes les modifications notables de `image-rs` sont documentées dans ce fichier.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et ce projet adhère au [Semantic Versioning](https://semver.org/lang/fr/).

## [0.1.0] - 2026-12-25

### Added
- `ImageManager` (`#![forbid(unsafe_code)]`) avec limites anti-bombes de décompression vérifiées avant décodage.
- Transformations fluides : `resize`, `scale`, `scale_down`, `cover`, `contain`, `crop`, `rotate90/180/270`, `flip_horizontal`, `flip_vertical`.
- Filtres (`grayscale`, `invert`, `brightness`, `blur`) et filigrane (`place` 9 ancres + opacité Porter-Duff).
- Encodage/décodage pur Rust PNG, JPEG, GIF et WebP + `to_data_uri()`.
