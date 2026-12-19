//! Formatage des tailles en unités binaires lisibles (o, Kio, Mio, Gio, Tio).

/// Formate un nombre d'octets en taille lisible, avec virgule décimale
/// française (ex. « 1,5 Gio »).
///
/// ```
/// assert_eq!(dev_cleaner::sizefmt::human_size(0), "0,0 o");
/// assert_eq!(dev_cleaner::sizefmt::human_size(512), "512,0 o");
/// assert_eq!(dev_cleaner::sizefmt::human_size(2048), "2,0 Kio");
/// ```
pub fn human_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["o", "Kio", "Mio", "Gio", "Tio"] {
        if value < 1024.0 || unit == "Tio" {
            let mut text = format!("{value:.1}");
            // L'affichage est en français : virgule décimale.
            if let Some(dot) = text.find('.') {
                text.replace_range(dot..dot + 1, ",");
            }
            return format!("{text} {unit}");
        }
        value /= 1024.0;
    }
    unreachable!("la boucle retourne toujours à l'itération Tio")
}

#[cfg(test)]
mod tests {
    use super::human_size;

    #[test]
    fn formatage_des_tailles() {
        assert_eq!(human_size(0), "0,0 o");
        assert_eq!(human_size(512), "512,0 o");
        assert_eq!(human_size(1024), "1,0 Kio");
        assert_eq!(human_size(3 * 1024 * 1024), "3,0 Mio");
        assert_eq!(human_size((2.5 * 1024.0 * 1024.0 * 1024.0) as u64), "2,5 Gio");
        // Au-delà du Tio, on reste en Tio comme la version Python.
        assert!(human_size(3 * 1024u64.pow(4)).ends_with("Tio"));
    }
}
