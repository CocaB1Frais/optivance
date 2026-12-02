//! Fichiers « à la demande » des clients cloud (OneDrive, Google Drive, Dropbox…).
//!
//! Un fichier resté dans le cloud apparaît avec sa taille complète mais n'occupe presque rien
//! sur le disque. OPTIVANCE compte la place réellement occupée (taille allouée) et transmet à
//! part la partie restée en ligne. Un fichier cloud conservé sur l'appareil (entièrement
//! téléchargé) a une taille allouée ≥ sa taille : il est compté normalement, sans partie en ligne.

/// FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_OFFLINE.
pub const CLOUD_ATTRIBUTES: u32 = 0x0040_0000 | 0x0004_0000 | 0x0000_1000;

/// Famille IO_REPARSE_TAG_CLOUD (0x9000001A) et ses variantes IO_REPARSE_TAG_CLOUD_1..F (0x9000x01A).
pub fn is_cloud_tag(tag: u32) -> bool {
    tag & 0xFFFF_0FFF == 0x9000_001A
}

/// Attributs signalant un contenu non présent localement (analyse standard).
pub fn has_cloud_attributes(attributes: u32) -> bool {
    attributes & CLOUD_ATTRIBUTES != 0
}

/// (taille comptée sur le disque, partie restée en ligne) d'un fichier cloud.
pub fn split(logical: u64, allocated: u64) -> (u64, u64) {
    let stored = logical.min(allocated);
    (stored, logical - stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_cloud_tags_only() {
        assert!(is_cloud_tag(0x9000_001A));
        assert!(is_cloud_tag(0x9000_101A) && is_cloud_tag(0x9000_F01A));
        for other in [0x8000_0017u32 /* WOF */, 0xA000_000C /* lien */, 0xA000_0003 /* jonction */, 0x9000_001B, 0] {
            assert!(!is_cloud_tag(other), "{other:#x}");
        }
    }

    #[test]
    fn recognizes_recall_and_offline_attributes() {
        assert!(has_cloud_attributes(0x0040_0000) && has_cloud_attributes(0x0004_0000) && has_cloud_attributes(0x1000));
        assert!(!has_cloud_attributes(0x20 | 0x400 | 0x200) /* archive, reparse, sparse */);
    }

    #[test]
    fn counts_only_what_is_stored() {
        // Resté dans le cloud : 4 Go en ligne, rien sur le disque.
        assert_eq!(split(4 << 30, 0), (0, 4 << 30));
        // Partiellement téléchargé.
        assert_eq!(split(1000, 256), (256, 744));
        // Conservé sur l'appareil (allocation arrondie au cluster) : compté normalement.
        assert_eq!(split(1000, 4096), (1000, 0));
    }
}
