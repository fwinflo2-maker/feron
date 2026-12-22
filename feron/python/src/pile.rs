//! Limites de la pile du fil en cours.
//!
//! L'interpréteur est récursif et s'exécute ici sur la pile que Python lui
//! donne, parfois petite. Connaître sa fin permet de continuer sur une pile
//! neuve au lieu de la dépasser.

use std::cell::Cell;

/// Marge gardée pour Python et les bibliothèques, en octets.
const MARGE: usize = 256 * 1024;

thread_local! {
    static PLANCHER: Cell<usize> = const { Cell::new(usize::MAX) };
}

/// Adresse à ne pas dépasser, ou 0 si le système ne la donne pas.
pub fn plancher() -> usize {
    PLANCHER.with(|p| {
        if p.get() == usize::MAX {
            p.set(debut_de_pile().map_or(0, |a| a + MARGE));
        }
        p.get()
    })
}

#[cfg(windows)]
fn debut_de_pile() -> Option<usize> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadStackLimits(basse: *mut usize, haute: *mut usize);
    }
    let (mut basse, mut haute) = (0, 0);
    // SAFETY : la fonction n'écrit que dans ces deux variables.
    unsafe { GetCurrentThreadStackLimits(&mut basse, &mut haute) };
    (basse != 0).then_some(basse)
}

#[cfg(target_os = "macos")]
fn debut_de_pile() -> Option<usize> {
    // SAFETY : ces fonctions lisent les réglages du fil en cours.
    unsafe {
        let fil = libc::pthread_self();
        let haute = libc::pthread_get_stackaddr_np(fil) as usize;
        haute.checked_sub(libc::pthread_get_stacksize_np(fil))
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn debut_de_pile() -> Option<usize> {
    let mut reglages = std::mem::MaybeUninit::<libc::pthread_attr_t>::uninit();
    let mut basse = std::ptr::null_mut();
    let mut taille = 0;
    // SAFETY : `reglages` est rempli par le premier appel, lu puis libéré ; en
    // cas d'échec, il n'est pas utilisé.
    unsafe {
        if libc::pthread_getattr_np(libc::pthread_self(), reglages.as_mut_ptr()) != 0 {
            return None;
        }
        let lu = libc::pthread_attr_getstack(reglages.as_ptr(), &mut basse, &mut taille);
        libc::pthread_attr_destroy(reglages.as_mut_ptr());
        (lu == 0 && !basse.is_null()).then_some(basse as usize)
    }
}
