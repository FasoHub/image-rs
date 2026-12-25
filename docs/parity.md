# Parité fonctionnelle — Image (Rust)

Référence Laravel PHP : `intervention/image`

| Fonctionnalité | Statut | Notes d’implémentation |
|---|---|---|
| Décodage / Encodage JPEG, PNG, WebP, GIF | Implémenté | Pur Rust (`#![forbid(unsafe_code)]`, `image 0.25`), `to_data_uri()` inclus |
| Redimensionnement (`resize`, `scale`, `scale_down`, `cover`, `contain`) | Implémenté | Filtre Triangle, ratio préservé, crop centré et letterbox |
| Recadrage (`crop`), rotation (`90`/`180`/`270`) et retournement (`flip`) | Implémenté | Vérification stricte anti-overflow des bornes |
| Filigrane (`place`) et filtres de base | Implémenté | 9 ancres, alpha-blending Porter-Duff, `grayscale`, `invert`, `brightness`, `blur` |
| Limites mémoire / protection contre les bombes de décompression | Implémenté | `Limits` vérifiés avant décodage (`into_dimensions`) + `image::Limits` |
| Encodage AVIF & orientation EXIF automatique | Planifié (`0.2.0`) | Feature flags optionnels |

> Ce tableau est mis à jour à chaque pull request ajoutant ou modifiant une fonctionnalité.
