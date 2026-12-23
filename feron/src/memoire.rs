//! Compte la mémoire que la commande prend au système, pour `--mémoire`.
//!
//! Tant que l'option n'est pas employée, chaque réservation ne coûte qu'un test.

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

// SAFETY : chaque appel va tel quel à l'allocateur du système, qui remplit le
// contrat ; rendre un pointeur nul est la façon prévue de refuser. Une taille
// tient toujours dans un `isize`, `Layout` le garantit.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for Compteur {
    unsafe fn alloc(&self, place: Layout) -> *mut u8 {
        if !noter(place.size() as isize) {
            return std::ptr::null_mut();
        }
        System.alloc(place)
    }

    unsafe fn alloc_zeroed(&self, place: Layout) -> *mut u8 {
        if !noter(place.size() as isize) {
            return std::ptr::null_mut();
        }
        System.alloc_zeroed(place)
    }

    unsafe fn dealloc(&self, adresse: *mut u8, place: Layout) {
        noter(-(place.size() as isize));
        System.dealloc(adresse, place);
    }

    unsafe fn realloc(&self, adresse: *mut u8, place: Layout, taille: usize) -> *mut u8 {
        let ajout = taille as isize - place.size() as isize;
        if !noter(ajout) {
            return std::ptr::null_mut();
        }
        System.realloc(adresse, place, taille)
    }
}
