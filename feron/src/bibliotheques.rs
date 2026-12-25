//! Bibliothèques Python dont le nom à installer n'est pas le nom à importer.

/// Nom à importer, puis nom sur pypi.org.
const NOMS: [(&str, &str); 25] = [
    ("Crypto", "pycryptodome"),
    ("MySQLdb", "mysqlclient"),
    ("OpenSSL", "pyOpenSSL"),
    ("PIL", "pillow"),
    ("attr", "attrs"),
    ("barcode", "python-barcode"),
    ("bs4", "beautifulsoup4"),
    ("can", "python-can"),
    ("cv2", "opencv-python"),
    ("dateutil", "python-dateutil"),
    ("discord", "discord.py"),
    ("docx", "python-docx"),
    ("dotenv", "python-dotenv"),
    ("fitz", "pymupdf"),
    ("git", "GitPython"),
    ("jwt", "PyJWT"),
    ("magic", "python-magic"),
    ("pptx", "python-pptx"),
    ("psycopg2", "psycopg2-binary"),
    ("serial", "pyserial"),
    ("skimage", "scikit-image"),
    ("sklearn", "scikit-learn"),
    ("telegram", "python-telegram-bot"),
    ("win32com", "pywin32"),
    ("yaml", "PyYAML"),
];

/// Ce qu'il faut installer pour pouvoir importer `module`.
pub fn a_installer(module: &str) -> &str {
    let module = module.split('.').next().unwrap_or(module);
    let trouve = NOMS.iter().find(|(importe, _)| *importe == module);
    trouve.map_or(module, |(_, installe)| installe)
}

/// Ce qu'il faut importer après avoir installé `paquet`, si le nom change.
pub fn a_importer(paquet: &str) -> Option<&'static str> {
    // Pour pip, « Discord.py » et « discord-py » sont le même nom.
    let normal = |nom: &str| nom.to_lowercase().replace(['_', '.'], "-");
    let trouve = NOMS
        .iter()
        .find(|(_, installe)| normal(installe) == normal(paquet));
    trouve.map(|(importe, _)| *importe)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_deux_noms() {
        assert_eq!(a_installer("PIL.Image"), "pillow");
        assert_eq!(a_installer("flask"), "flask");
        assert_eq!(a_importer("Pillow"), Some("PIL"));
        assert_eq!(a_importer("discord-py"), Some("discord"));
        assert_eq!(a_importer("flask"), None);
    }
}
