//! La liste de ceux à qui un fichier est ouvert ou interdit : ni le Mac ni Windows ne la donnent avec les droits ordinaires.
//! Ce que le fichier tient de son dossier, le système le recalcule.
use std::fs::File;
use std::io;

#[cfg(target_os = "macos")]
pub(super) fn recopier(ancien: &File, neuf: &File) -> io::Result<()> {
    use rustix::fs::{copyfile_state_alloc, copyfile_state_free, fcopyfile, CopyfileFlags};
    let etat = copyfile_state_alloc()?;
    // SAFETY : `etat` vient d'être alloué, ne sert qu'ici et n'est rendu qu'une fois, après la copie.
    let copie = unsafe {
        let copie = fcopyfile(ancien, neuf, etat, CopyfileFlags::ACL);
        copyfile_state_free(etat)?;
        copie
    };
    Ok(copie?)
}

#[cfg(windows)]
pub(super) fn recopier(ancien: &File, neuf: &File) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::{LocalFree, HANDLE, HLOCAL, WIN32_ERROR};
    use windows::Win32::Security::Authorization::{GetSecurityInfo, SetSecurityInfo, SE_FILE_OBJECT};
    use windows::Win32::Security::{
        GetSecurityDescriptorControl, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        SE_DACL_PROTECTED, UNPROTECTED_DACL_SECURITY_INFORMATION,
    };
    let dit = |rendu: WIN32_ERROR| if rendu.0 == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(rendu.0.cast_signed())) };
    let (mut liste, mut porteur, mut controle, mut revision) = (std::ptr::null_mut(), PSECURITY_DESCRIPTOR::default(), 0, 0);
    // SAFETY : les deux fichiers restent ouverts jusqu'au retour. `liste` pointe dans `porteur`, que Windows alloue et que LocalFree
    // rend une seule fois, quand plus rien ne s'en sert.
    unsafe {
        dit(GetSecurityInfo(HANDLE(ancien.as_raw_handle()), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION, None, None, Some(&mut liste), None, Some(&mut porteur)))?;
        let pose = GetSecurityDescriptorControl(porteur, &mut controle, &mut revision).map_err(io::Error::from).and_then(|()| {
            // Coupée de son dossier, elle le reste : sinon un accès retiré par l'utilisateur reviendrait.
            let coupee = controle & SE_DACL_PROTECTED.0 != 0;
            let heritage = if coupee { PROTECTED_DACL_SECURITY_INFORMATION } else { UNPROTECTED_DACL_SECURITY_INFORMATION };
            dit(SetSecurityInfo(HANDLE(neuf.as_raw_handle()), SE_FILE_OBJECT, DACL_SECURITY_INFORMATION | heritage, None, None, Some(liste), None))
        });
        LocalFree(Some(HLOCAL(porteur.0)));
        pose
    }
}
