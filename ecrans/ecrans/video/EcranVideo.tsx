// L'écran d'une vidéo et sa barre du haut : le titre modifiable sur place, ce qui manque, l'étape, la vidéo d'avant et d'après.
import { ChevronLeft, ChevronRight, ListChecks, Pencil, Scissors, Smartphone } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { useAvis } from '../../composants/Avis.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { aller, lienVideo, noterParametres } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { choisirDossier, useDossier, useVideos } from '../../donnees/dossierChoisi.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { VideoDetail } from '../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { OUVRIR } from '../../textes/controle.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/video.ts';
import { MONTER, OUVRIR_MONTAGE } from '../../textes/montage.ts';
import { useMonter } from '../montage/useMonter.ts';
import { ENVOYER } from '../../textes/envoi.ts';
import { useEnvoyer } from '../envoi/useEnvoyer.ts';
import { nomEtape } from '../../textes/videos.ts';
import { sectionsEtapes, useClassement } from '../videos/classement.ts';
import { CLE_ORDRE } from '../videos/ordre.ts';
import { reponseDe } from './controle/reponse.ts';
import { fichierRegarde } from './regarde.ts';

/** L'ordre de la liste d'où l'on vient, sans les vidéos d'un autre dossier ; à défaut, celui de toutes. */
function ordreVu(id: string, toutes: string[]): string[] {
	const presentes = new Set(toutes);
	try {
		const lu = JSON.parse(sessionStorage.getItem(CLE_ORDRE) ?? 'null') as { version?: unknown; ids?: unknown } | null;
		if (lu?.version === 1 && Array.isArray(lu.ids) && lu.ids.includes(id)) return lu.ids.filter((un): un is string => presentes.has(un as string));
	} catch (erreur) {
		console.warn('Ordre de la liste illisible', erreur);
	}
	return toutes;
}

function Titre({ video, titre }: { video: string; titre: string }) {
	const [saisi, setSaisi] = useState<string | null>(null);
	const champ = useRef<HTMLInputElement>(null);
	const crayon = useRef<HTMLButtonElement>(null);
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	/** Le champ disparaît avec le clavier : le crayon le reprend, sauf si la personne l'a déjà emmené ailleurs. */
	const fermer = () => {
		const rendre = document.activeElement === champ.current;
		flushSync(() => setSaisi(null));
		if (rendre) crayon.current?.focus();
	};
	// Entrée puis un clic ailleurs : le second geste ne renvoie pas le même titre.
	const noter = () => {
		if (enCours) return;
		const nouveau = saisi?.trim();
		if (!nouveau || nouveau === titre) return fermer();
		agir({ type: 'renommer', video, titre: nouveau }).then((fait) => { fermer(); direAvecAnnuler(T.TITRE_CHANGE, fait); }, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	};
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key === 'Enter') noter();
		if (evenement.key === 'Escape') { evenement.stopPropagation(); fermer(); }
	};
	if (saisi !== null) {
		return (
			<input ref={champ} className="titre-saisi" aria-label={T.TITRE} value={saisi} maxLength={NOM_CARACTERES} readOnly={enCours} autoFocus
				onFocus={({ target }) => target.select()} onChange={({ target }) => setSaisi(target.value)} onKeyDown={surTouche} onBlur={noter} />
		);
	}
	return (
		<div className="titre-ligne">
			<Infobulle texte={titre} siCoupe><h1 className="coupe">{fr(titre)}</h1></Infobulle>
			<BoutonIcone ref={crayon} icone={Pencil} nom={T.RENOMMER} onClick={() => setSaisi(titre)} />
		</div>
	);
}

/** Ce que l'étape demande ; quand elle ne demande plus rien, la réponse du contrôle, qui ouvre son volet. */
function CeQuiManque({ detail: { fiche, vue, controle } }: { detail: VideoDetail }) {
	const manque = vue.manque.filter(({ maintenant }) => maintenant).map(({ quoi }) => quoi);
	if (manque.length > 0) return <p className="coupe">{fr(T.ilManque(manque))}</p>;
	if (vue.fichier !== 'present' || fiche.etape.type !== 'en_cours' || controle === null) return null;
	return <Infobulle texte={OUVRIR}><button type="button" className="vers-controle" onClick={() => noterParametres({ onglet: 'controle' })}>{fr(reponseDe(controle).texte)}</button></Infobulle>;
}

export function EcranVideo({ detail, children }: { detail: VideoDetail; children: ReactNode }) {
	const { fiche, vue } = detail;
	const demarrage = useLecture({ type: 'demarrage' }).donnees;
	const videos = useVideos().donnees;
	const dossier = useDossier();
	// Trouvée par la recherche ou créée ailleurs : le menu suit la vidéo ouverte, sinon sa liste ne la montrerait pas.
	useEffect(() => { if (dossier !== null && dossier.id !== vue.source) choisirDossier(vue.source); }, [fiche.id, vue.source]);
	const listes = demarrage?.atelier?.fiche.listes ?? [];
	const ordre = ordreVu(fiche.id, videos?.map(({ id }) => id) ?? []);
	const rang = ordre.indexOf(fiche.id);
	const { classer } = useClassement([vue], listes);
	const sections = sectionsEtapes(listes, (etape) => void classer([fiche.id], etape), { actuelle: fiche.etape, fins: ['a_trier', 'publiee', 'abandonnee'] });
	const voisine = (pas: number) => aller(lienVideo(ordre[rang + pas]));
	const envoyer = useEnvoyer();
	const { monter, enCours } = useMonter();
	// La version regardée, et la couverture quand elle est là ; la légende suit la vidéo.
	const couverture = detail.fichiers.find(({ chemin }) => chemin === fiche.pieces.couverture?.chemin);
	const aEnvoyer = [fichierRegarde(detail), couverture].flatMap((un) => (un ? [{ type: 'video' as const, video: fiche.id, chemin: un.chemin }] : []));
	const entete = (
		<>
			<Titre video={fiche.id} titre={fiche.titre} />
			<CeQuiManque detail={detail} />
		</>
	);
	const outils = (
		<>
			<Menu nom={T.ETAPE} texte={nomEtape(fiche.etape, listes)} icone={ListChecks} sections={sections} />
			<Bouton icone={Scissors} enCours={enCours} onClick={() => void monter(vue)}>{vue.montage ? OUVRIR_MONTAGE : MONTER}</Bouton>
			<BoutonIcone icone={Smartphone} nom={ENVOYER} disabled={fichierRegarde(detail) === null} onClick={() => envoyer(aEnvoyer, fiche.id)} />
			<div className="voisines">
				<BoutonIcone icone={ChevronLeft} nom={T.PRECEDENTE} disabled={rang <= 0} onClick={() => voisine(-1)} />
				<BoutonIcone icone={ChevronRight} nom={T.SUIVANTE} disabled={rang < 0 || rang >= ordre.length - 1} onClick={() => voisine(1)} />
			</div>
		</>
	);
	return <Ecran titre={fiche.titre} entete={entete} outils={outils} className="finition">{children}</Ecran>;
}
