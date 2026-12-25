# FasoHub Image for Laravel Rust (`fasohub-image`)

> Manipulation, redimensionnement et conversion d'images pour Laravel Rust — port idiomatique de `intervention/image`.

[![Priorité](https://img.shields.io/badge/priorit%C3%A9-P1-blue)](https://github.com/FasoHub/ecosystem)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-green.svg)](LICENSE)

## À propos

`fasohub-image` fait partie de l’écosystème [FasoHub](https://github.com/FasoHub/ecosystem). Il porte les fonctionnalités de `intervention/image` vers **Laravel Rust**.

- Dépôt Go frère : [`FasoHub/image-go`](https://github.com/FasoHub/image-go)
- Roadmap globale : [`FasoHub/ecosystem`](https://github.com/FasoHub/ecosystem)
- Suivi de parité : [`docs/parity.md`](docs/parity.md)

## Installation

```bash
cargo add fasohub-image
```

## Compatibilité

| `fasohub-image` | Laravel Rust | Référence Laravel PHP |
|---|---|---|
| `0.1.x` (en préparation) | `0.4.x` | `11.x`, `12.x` (`intervention/image`) |

## Développement local

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Contribuer & Sécurité

Consulte [CONTRIBUTING.md](CONTRIBUTING.md) et [SECURITY.md](SECURITY.md).

## Licence

Distribué sous licence [MIT](LICENSE).
