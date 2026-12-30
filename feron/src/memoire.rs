//! Donne la mémoire à la commande, et la compte pour `--mémoire`.
//!
//! Tant que l'option n'est pas employée, compter ne coûte qu'un test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};

/// Au-delà de la limite, place laissée à l'instruction en cours : le programme
/// s'arrête d'ordinaire avant, avec un message situé.
const MARGE: isize = 256 * 1024 * 1024;

static COMPTE: AtomicBool = AtomicBool::new(false);
static PRISE: AtomicIsize = AtomicIsize::new(0);
static LIMITE: AtomicIsize = AtomicIsize::new(isize::MAX);

struct Compteur;

#[global_allocator]
static COMPTEUR: Compteur = Compteur;

/// Commence à compter, avec `limite` octets au plus.
pub fn limiter(limite: usize) {
    let limite = isize::try_from(limite).unwrap_or(isize::MAX);
    LIMITE.store(limite.saturating_add(MARGE), Relaxed);
    COMPTE.store(true, Relaxed);
}

/// Octets pris depuis [`limiter`].
pub fn prise() -> usize {
    usize::try_from(PRISE.load(Relaxed)).unwrap_or(0)
}

/// Note `octets` de plus, ou de moins. Refuse ce qui dépasserait la marge.
fn noter(octets: isize) -> bool {
    if !COMPTE.load(Relaxed) {
        return true;
    }
    let avant = PRISE.fetch_add(octets, Relaxed);
    if octets > 0 && avant.saturating_add(octets) > LIMITE.load(Relaxed) {
        PRISE.fetch_sub(octets, Relaxed);
        return false;
    }
    true
}

/// Petits blocs, ceux des textes, des fiches et des listes courtes. Le système
/// met longtemps à en donner un et y ajoute son en-tête ; ici, un bloc rendu
/// attend sur une pile le prochain de sa taille. Chaque fil a les siennes : il
/// n'y a rien à verrouiller. Un bloc rendu par un autre fil que le sien reste
/// chez celui qui l'a rendu.
mod petits {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::{Cell, UnsafeCell};
    use std::ptr::null_mut;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Les tailles vont de 8 en 8 jusqu'à celle-ci.
    const TAILLE_MAX: usize = 256;
    const PAS: usize = 8;
    const RANGS: usize = TAILLE_MAX / PAS + 1;
    /// Ce qui est demandé au système à la fois.
    const RESERVE: usize = 64 * 1024;

    /// Écrit au début d'un bloc libre.
    struct Libre {
        suivant: *mut Libre,
    }

    /// Écrit au début d'une réserve entamée qu'un fil laisse en finissant.
    struct Reste {
        suivant: *mut Reste,
        fin: *mut u8,
    }

    struct Fil {
        libres: [Cell<*mut Libre>; RANGS],
        debut: Cell<*mut u8>,
        fin: Cell<*mut u8>,
        /// Le gardien de ce fil est inscrit, ou en train de l'être.
        garde: Cell<bool>,
    }

    thread_local! {
        static FIL: Fil = const {
            Fil {
                libres: [const { Cell::new(null_mut()) }; RANGS],
                debut: Cell::new(null_mut()),
                fin: Cell::new(null_mut()),
                garde: Cell::new(false),
            }
        };
        static GARDIEN: Gardien = const { Gardien };
    }

    /// Donne à la fin d'un fil ses blocs libres aux autres.
    struct Gardien;

    impl Drop for Gardien {
        fn drop(&mut self) {
            FIL.with(|fil| commun(|c| c.recevoir(fil)));
        }
    }

    /// Tout fil qui retient des blocs inscrit son gardien, une seule fois. La
    /// marque est posée avant : l'inscription peut elle-même demander de la
    /// mémoire, et ne doit pas recommencer.
    #[inline(always)]
    fn garder(fil: &Fil) {
        if !fil.garde.replace(true) {
            let _ = GARDIEN.try_with(|_| ());
        }
    }

    /// Ce que les fils finis ont laissé.
    struct Commun {
        libres: [*mut Libre; RANGS],
        restes: *mut Reste,
    }

    struct Partage(AtomicBool, UnsafeCell<Commun>);

    // SAFETY : le contenu n'est touché que par `commun`, un fil à la fois.
    #[allow(unsafe_code)]
    unsafe impl Sync for Partage {}

    static COMMUN: Partage = Partage(
        AtomicBool::new(false),
        UnsafeCell::new(Commun {
            libres: [null_mut(); RANGS],
            restes: null_mut(),
        }),
    );

    /// Un verrou de la bibliothèque standard pourrait lui-même demander de la
    /// mémoire. Celui-ci n'est pris que quelques instants, et rarement.
    fn commun<T>(faire: impl FnOnce(&mut Commun) -> T) -> T {
        while COMMUN.0.swap(true, Ordering::Acquire) {
            std::thread::yield_now();
        }
        // SAFETY : le verrou est pris, et `faire` ne peut pas le reprendre : ce
        // module ne lui donne que des opérations sur des pointeurs.
        #[allow(unsafe_code)]
        let resultat = faire(unsafe { &mut *COMMUN.1.get() });
        COMMUN.0.store(false, Ordering::Release);
        resultat
    }

    impl Commun {
        #[allow(unsafe_code)]
        fn recevoir(&mut self, fil: &Fil) {
            for (rang, place) in fil.libres.iter().enumerate() {
                let premier = place.replace(null_mut());
                if premier.is_null() {
                    continue;
                }
                if !self.libres[rang].is_null() {
                    // SAFETY : une pile ne contient que des blocs libres, dont
                    // le début dit le suivant.
                    unsafe {
                        let mut dernier = premier;
                        while !(*dernier).suivant.is_null() {
                            dernier = (*dernier).suivant;
                        }
                        (*dernier).suivant = self.libres[rang];
                    }
                }
                self.libres[rang] = premier;
            }
            let (debut, fin) = (fil.debut.replace(null_mut()), fil.fin.replace(null_mut()));
            if fin as usize - debut as usize >= TAILLE_MAX {
                let reste = debut.cast::<Reste>();
                // SAFETY : cette place n'a été donnée à personne, elle est
                // assez grande et alignée sur 8 octets.
                unsafe {
                    reste.write(Reste {
                        suivant: self.restes,
                        fin,
                    });
                }
                self.restes = reste;
            }
        }
    }

    /// Rang de la pile de ces blocs, ou `None` s'ils sont l'affaire du système.
    /// Il ne dépend que de `place` : un bloc revient là d'où il vient.
    #[inline(always)]
    pub fn rang(place: Layout) -> Option<usize> {
        (place.size() <= TAILLE_MAX && place.align() <= PAS).then(|| place.size().div_ceil(PAS))
    }

    /// Un bloc de ce rang, nul s'il n'y a plus de mémoire.
    #[inline(always)]
    #[allow(unsafe_code)]
    pub fn prendre(rang: usize) -> *mut u8 {
        FIL.with(|fil| {
            let bloc = fil.libres[rang].get();
            if !bloc.is_null() {
                // SAFETY : une pile ne contient que des blocs libres, dont le
                // début dit le suivant.
                fil.libres[rang].set(unsafe { (*bloc).suivant });
                return bloc.cast();
            }
            entamer(fil, rang)
        })
    }

    #[inline]
    fn entamer(fil: &Fil, rang: usize) -> *mut u8 {
        let taille = rang * PAS;
        let debut = fil.debut.get();
        if fil.fin.get() as usize - debut as usize >= taille {
            fil.debut.set(debut.wrapping_add(taille));
            return debut;
        }
        remplir(fil, rang)
    }

    #[cold]
    #[inline(never)]
    #[allow(unsafe_code)]
    fn remplir(fil: &Fil, rang: usize) -> *mut u8 {
        let (libres, reste) = commun(|c| {
            let libres = std::mem::replace(&mut c.libres[rang], null_mut());
            let reste = c.restes;
            if libres.is_null() && !reste.is_null() {
                // SAFETY : `recevoir` a écrit ce début de réserve.
                c.restes = unsafe { (*reste).suivant };
                return (libres, reste);
            }
            (libres, null_mut())
        });
        if !libres.is_null() {
            fil.libres[rang].set(libres);
            garder(fil);
            return prendre(rang);
        }
        let (debut, fin) = if reste.is_null() {
            // SAFETY : la taille n'est pas nulle.
            let debut = unsafe { System.alloc(Layout::new::<[u64; RESERVE / 8]>()) };
            if debut.is_null() {
                return debut;
            }
            (debut, debut.wrapping_add(RESERVE))
        } else {
            // SAFETY : comme plus haut ; ce reste n'est plus qu'à ce fil.
            (reste.cast(), unsafe { (*reste).fin })
        };
        fil.debut.set(debut);
        fil.fin.set(fin);
        let bloc = entamer(fil, rang);
        // Le gardien s'inscrit une fois la réserve en place : s'il demande de la
        // mémoire, il y en a.
        garder(fil);
        bloc
    }

    /// Rend un bloc.
    ///
    /// # Safety
    ///
    /// Il vient de [`prendre`], au même rang, et ne sert plus.
    #[inline(always)]
    #[allow(unsafe_code)]
    pub unsafe fn rendre(rang: usize, bloc: *mut u8) {
        FIL.with(|fil| {
            let bloc = bloc.cast::<Libre>();
            // SAFETY : le bloc ne sert plus ; un rang donne au moins 8 octets,
            // alignés sur 8.
            unsafe {
                bloc.write(Libre {
                    suivant: fil.libres[rang].get(),
                });
            }
            fil.libres[rang].set(bloc);
            // Un fil peut ne faire que rendre les blocs d'un autre.
            garder(fil);
        });
    }
}

// SAFETY : un petit bloc vient de `petits` et y retourne, un autre du système :
// `petits::rang` en décide d'après la seule description du bloc, la même quand
// il est pris et quand il est rendu. Rendre un pointeur nul est la façon prévue
// de refuser. Une taille tient toujours dans un `isize`, `Layout` le garantit.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for Compteur {
    #[inline]
    unsafe fn alloc(&self, place: Layout) -> *mut u8 {
        if !noter(place.size() as isize) {
            return std::ptr::null_mut();
        }
        match petits::rang(place) {
            Some(rang) => petits::prendre(rang),
            None => System.alloc(place),
        }
    }

    unsafe fn alloc_zeroed(&self, place: Layout) -> *mut u8 {
        if !noter(place.size() as isize) {
            return std::ptr::null_mut();
        }
        let Some(rang) = petits::rang(place) else {
            return System.alloc_zeroed(place);
        };
        let bloc = petits::prendre(rang);
        if !bloc.is_null() {
            bloc.write_bytes(0, place.size());
        }
        bloc
    }

    #[inline]
    unsafe fn dealloc(&self, adresse: *mut u8, place: Layout) {
        noter(-(place.size() as isize));
        match petits::rang(place) {
            Some(rang) => petits::rendre(rang, adresse),
            None => System.dealloc(adresse, place),
        }
    }

    unsafe fn realloc(&self, adresse: *mut u8, place: Layout, taille: usize) -> *mut u8 {
        // L'appelant garantit que cette taille convient à cet alignement.
        let nouvelle = Layout::from_size_align_unchecked(taille, place.align());
        let (avant, apres) = (petits::rang(place), petits::rang(nouvelle));
        if avant.is_some() && avant == apres || avant.is_none() && apres.is_none() {
            let ajout = taille as isize - place.size() as isize;
            if !noter(ajout) {
                return std::ptr::null_mut();
            }
            if avant.is_some() {
                return adresse;
            }
            return System.realloc(adresse, place, taille);
        }
        let bloc = self.alloc(nouvelle);
        if !bloc.is_null() {
            bloc.copy_from_nonoverlapping(adresse, taille.min(place.size()));
            self.dealloc(adresse, place);
        }
        bloc
    }
}

#[cfg(test)]
mod tests {
    /// Chaque texte est écrit, agrandi, relu puis rendu, au besoin par un autre
    /// fil que celui qui l'a créé.
    #[test]
    fn les_blocs_ne_se_mêlent_pas() {
        let remplir = |graine: usize| -> Vec<(usize, Vec<u8>)> {
            let mut blocs = Vec::new();
            for i in 0..4000 {
                let taille = 1 + (i * 37 + graine * 11) % 400;
                let mut bloc = vec![(i % 251) as u8; taille];
                if i % 3 == 0 {
                    bloc.extend(std::iter::repeat_n((i % 251) as u8, i % 90));
                    bloc.shrink_to_fit();
                }
                assert!(vec![0u8; taille].iter().all(|o| *o == 0));
                blocs.push((i, bloc));
                if i % 5 == 0 {
                    blocs.swap_remove(blocs.len() / 2);
                }
            }
            blocs
        };
        for tour in 0..4 {
            let fils: Vec<_> = (0..4)
                .map(|n| std::thread::spawn(move || remplir(n + tour)))
                .collect();
            for fil in fils {
                for (i, bloc) in fil.join().unwrap() {
                    assert!(bloc.iter().all(|o| *o == (i % 251) as u8));
                }
            }
        }
    }

    #[test]
    fn les_alignements_sont_tenus() {
        #[repr(align(64))]
        struct Large([u8; 64]);
        for _ in 0..100 {
            let (a, b) = (Box::new(Large([1; 64])), Box::new(7u64));
            assert_eq!(&raw const *a as usize % 64, 0);
            assert_eq!(&raw const *b as usize % 8, 0);
            assert_eq!(u64::from(a.0[63]) + *b, 8);
        }
    }
}
