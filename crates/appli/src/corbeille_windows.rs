//! La corbeille de Windows. Rien ici n'efface : ce qui ne peut pas y aller reste à sa place.
use regie_commandes::{PanneCorbeille, Regie};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows::core::{implement, Ref, Result, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::E_ABORT;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    FileOperation, IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem, SHCreateItemFromParsingName, FOFX_ADDUNDORECORD, FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE, FOF_NO_UI,
};

/// TSF_DELETE_RECYCLE_IF_POSSIBLE : sans lui, Windows effacerait pour de bon (clé USB, fichier trop gros pour la corbeille).
const IRA_A_LA_CORBEILLE: u32 = 0x80;

#[derive(Clone, Default)]
struct Suite {
    sans_corbeille: Arc<AtomicBool>,
    jete: Arc<AtomicBool>,
}

#[implement(IFileOperationProgressSink)]
struct Guet(Suite);

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Guet_Impl {
    fn PreDeleteItem(&self, drapeaux: u32, _: Ref<'_, IShellItem>) -> Result<()> {
        if drapeaux & IRA_A_LA_CORBEILLE == 0 {
            self.0.sans_corbeille.store(true, Ordering::SeqCst);
            return Err(E_ABORT.into());
        }
        Ok(())
    }
    fn PostDeleteItem(&self, _: u32, _: Ref<'_, IShellItem>, rendu: HRESULT, dans_la_corbeille: Ref<'_, IShellItem>) -> Result<()> {
        self.0.jete.store(rendu.is_ok() && dans_la_corbeille.is_some(), Ordering::SeqCst);
        Ok(())
    }
    // Le reste du contrat de Windows ne sert pas à jeter.
    fn StartOperations(&self) -> Result<()> { Ok(()) }
    fn FinishOperations(&self, _: HRESULT) -> Result<()> { Ok(()) }
    fn PreRenameItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostRenameItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<'_, IShellItem>) -> Result<()> { Ok(()) }
    fn PreMoveItem(&self, _: u32, _: Ref<'_, IShellItem>, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostMoveItem(&self, _: u32, _: Ref<'_, IShellItem>, _: Ref<'_, IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<'_, IShellItem>) -> Result<()> { Ok(()) }
    fn PreCopyItem(&self, _: u32, _: Ref<'_, IShellItem>, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostCopyItem(&self, _: u32, _: Ref<'_, IShellItem>, _: Ref<'_, IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<'_, IShellItem>) -> Result<()> { Ok(()) }
    fn PreNewItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn PostNewItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<'_, IShellItem>) -> Result<()> { Ok(()) }
    fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> { Ok(()) }
    fn ResetTimer(&self) -> Result<()> { Ok(()) }
    fn PauseTimer(&self) -> Result<()> { Ok(()) }
    fn ResumeTimer(&self) -> Result<()> { Ok(()) }
}

pub(crate) fn brancher(regie: Regie) -> Regie {
    regie.avec_corbeille(Box::new(jeter))
}

fn jeter(fichier: &Path) -> std::result::Result<(), PanneCorbeille> {
    let nom = HSTRING::from(fichier.as_os_str());
    let suite = Suite::default();
    let pour_le_fil = suite.clone();
    // Un fil neuf par fichier : Windows veut y être réglé d'une façon que celui qui appelle ne garantit pas.
    let rendu = std::thread::Builder::new().spawn(move || dans_son_fil(&nom, pour_le_fil)).map_err(|_| PanneCorbeille::Refusee)?.join();
    if suite.jete.load(Ordering::SeqCst) {
        return Ok(());
    }
    // Le code seul : le message de Windows peut porter le chemin.
    eprintln!("la corbeille a refusé un fichier : {:?}", rendu.map(|r| r.map_err(|panne| panne.code())));
    Err(if suite.sans_corbeille.load(Ordering::SeqCst) { PanneCorbeille::Absente } else { PanneCorbeille::Refusee })
}

fn dans_son_fil(nom: &HSTRING, suite: Suite) -> Result<()> {
    // SAFETY: ce fil est neuf, et chaque réglage réussi est défait ci-dessous par lui-même.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
    let rendu = demander(nom, suite);
    // SAFETY: `demander` a rendu tous ses objets.
    unsafe { CoUninitialize() };
    rendu
}

fn demander(nom: &HSTRING, suite: Suite) -> Result<()> {
    let guet: IFileOperationProgressSink = Guet(suite).into();
    // SAFETY: des appels ordinaires à Windows, sur des objets qui vivent jusqu'à la fin de cette fonction.
    unsafe {
        let geste: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        geste.SetOperationFlags(FOF_NO_UI | FOFX_ADDUNDORECORD | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE)?;
        let element: IShellItem = SHCreateItemFromParsingName(nom, None)?;
        geste.DeleteItem(&element, &guet)?;
        geste.PerformOperations()
    }
}

#[cfg(test)]
mod essais {
    /// Laisse un petit fichier dans la corbeille de qui le lance.
    #[test]
    #[ignore = "touche la vraie corbeille"]
    fn un_fichier_part_a_la_vraie_corbeille() {
        let fichier = std::env::temp_dir().join(format!("regie-essai-corbeille-{}.txt", std::process::id()));
        assert!(std::fs::write(&fichier, "essai").is_ok());
        assert!(super::jeter(&fichier).is_ok());
        assert!(!fichier.exists());
    }

    #[test]
    fn un_fichier_absent_est_refuse() {
        assert!(super::jeter(&std::env::temp_dir().join("regie-jamais-la.txt")).is_err());
    }
}
