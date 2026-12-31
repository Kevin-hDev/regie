// « Exporter », puis « Arrêter » tant que la vidéo se fabrique, qu'elle ait été lancée d'ici, d'un autre onglet ou par une IA.
import { Upload } from 'lucide-react';
import { useEffect, type KeyboardEvent } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Infobulle } from '../../../composants/Infobulle.tsx';
import { Rondeau } from '../../../composants/Progres.tsx';
import { exportEnCours } from '../../../donnees/relecture.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { dureeDe, dureeMesuree } from '../../../montage/temps.ts';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import type { MontageVu } from '../../../plateforme/contrat/MontageVu.ts';
import type { Travail } from '../../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { GENRES, arreter, avancee, partDe } from '../../../textes/coquille.ts';
import { EXPORTER, SANS_RIEN } from '../../../textes/exportMontage.ts';
import { fr } from '../../../textes/francais.ts';
import { TROP_RECENT } from '../../../textes/montage.ts';
import { avecCommande } from '../../../textes/raccourcis.ts';
import { ARRETER } from '../../../textes/video.ts';
import { fermerExport, ouvrirExport, useExportOuvert } from './demande.ts';

type Export = { travail: Travail | undefined; /** Ce qui empêche d'exporter. */ raison: string | null; ouverte: boolean; ouvrir: () => void };

/** Le bouton et son raccourci ouvrent la même feuille, aux mêmes conditions. */
export function useExport({ montage, lecture_seule }: MontageVu, lecteur: LecteurMontage): Export {
	const { video } = montage;
	const travail = exportEnCours(useLecture({ type: 'travaux' }).donnees, video);
	const raison = lecture_seule ? TROP_RECENT : dureeDe(montage, dureeMesuree(montage)) === 0 ? SANS_RIEN : null;
	const demandee = useExportOuvert(video);
	const ouverte = demandee && raison === null;
	const dire = useAvis();
	useEffect(() => () => fermerExport(video), [video]);
	useEffect(() => { if (ouverte) lecteur.pause(); }, [ouverte]);
	// Laissée en attente, la feuille s'ouvrirait toute seule au premier plan ajouté.
	useEffect(() => { if (demandee && raison !== null) { fermerExport(video); dire(raison); } }, [demandee, raison]);
	const ouvrir = () => { if (raison === null && travail === undefined) ouvrirExport(video); };
	return { travail, raison, ouverte, ouvrir };
}

/** `dansRail` : quand la place manque, il va dans la colonne « Ajouter », qu'on voit toujours. */
export function BoutonExport({ sortie: { travail, raison, ouvrir }, dansRail = false }: { sortie: Export; dansRail?: boolean }) {
	const { agir } = useAction();
	const dire = useAvis();
	const icone = dansRail ? 'icone' : 'icone petite';
	const stopper = ({ id }: Travail) => void agir({ type: 'arreter_travail', travail: id }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	// Entrée, encore tenue depuis la feuille, arrêterait ce qu'elle vient de lancer.
	const surTouche = (evenement: KeyboardEvent) => { if (evenement.repeat) evenement.preventDefault(); };
	return (
		<Infobulle texte={travail ? arreter(GENRES.export) : raison ?? `${EXPORTER} (${avecCommande('E')})`}>
			<button type="button" className={dansRail ? 'exporter' : `bouton exporter ${travail ? 'arrete' : 'fort'}`} aria-disabled={(!travail && raison !== null) || undefined} onKeyDown={surTouche} onClick={() => (travail ? stopper(travail) : ouvrir())}>
				{travail ? <Rondeau part={partDe(travail.etat)} /> : <Upload className={icone} aria-hidden />}
				<span className="coupe">{fr(travail ? ARRETER : EXPORTER)}</span>
				{travail?.etat.type === 'en_cours' && <span className="part">{fr(avancee(travail.etat))}</span>}
			</button>
		</Infobulle>
	);
}
