//! Différence entre l'heure locale et l'heure universelle, en minutes.

/// Windows donne les deux heures ; leur écart suffit.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn decalage() -> i64 {
    /// Année, mois, jour de la semaine, jour, heure, minute, seconde, ms.
    type Heure = [u16; 8];
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(heure: *mut Heure);
        fn GetSystemTime(heure: *mut Heure);
    }
    let (mut locale, mut universelle): (Heure, Heure) = ([0; 8], [0; 8]);
    // SAFETY : SYSTEMTIME est exactement une suite de huit entiers de 16 bits,
    // et les deux tableaux vivent pendant les appels.
    unsafe {
        GetSystemTime(&mut universelle);
        GetLocalTime(&mut locale);
    }
    let minutes = |h: &Heure| i64::from(h[4]) * 60 + i64::from(h[5]);
    // Les deux heures sont au plus à un jour l'une de l'autre.
    let jours = match (locale[3], universelle[3]) {
        (a, b) if a == b => 0,
        // Un jour qui vaut 1 après la fin du mois est le lendemain.
        (a, b) if a == b + 1 || (a == 1 && b > 2) => 1,
        _ => -1,
    };
    let ecart = jours * 1440 + minutes(&locale) - minutes(&universelle);
    // La minute a pu changer entre les deux appels.
    (ecart + 7).div_euclid(15) * 15
}

/// Ailleurs, la commande `date` connaît le fuseau de l'ordinateur.
#[cfg(not(windows))]
pub fn decalage() -> i64 {
    let sortie = std::process::Command::new("date").arg("+%z").output();
    let texte = sortie.map_or_else(
        |_| String::new(),
        |s| String::from_utf8_lossy(&s.stdout).trim().to_string(),
    );
    // « +0130 » : une heure et trente minutes d'avance.
    match texte.parse::<i64>() {
        Ok(n) => n / 100 * 60 + n % 100,
        Err(_) => 0,
    }
}
