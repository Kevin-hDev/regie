// Ce qu'on fait des fichiers déposés sur la fenêtre, et l'ajout de dossier qui n'a pas abouti. Posé une seule fois.
import { FolderPlus } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { aller, lienVideo, lireRoute } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { Depot as Tombe } from '../../plateforme/contrat/Depot.ts';
import { choisirDossier } from '../../donnees/dossierChoisi.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { AJOUT_RATE, PLUS_TARD, videosAjoutees } from '../../textes/lancement.ts';
import { AJOUTER } from '../../textes/reglages.ts';
import { sonsAjoutes } from '../../textes/sons.ts';
import { AILLEURS, AJOUTER_DOSSIER, AJOUTER_SON_DOSSIER, COPIER, DEJA_SUIVI, DEPOSEE, EXAMEN_DEPOT, OUVRIR_COURT, etAutres } from '../../textes/videos.ts';
import { useAjouter } from '../bibliotheque/ajout.ts';
import { FichiersRefuses } from '../bibliotheque/Ajouter.tsx';
import { rayonDe } from '../bibliotheque/rayons.ts';
import { pourLeMontage } from '../montage/depot.ts';
import { pourLaCouverture } from '../video/couverture/depot.ts';
import { ajouterAuxOutils } from '../outils/liste.ts';
import { ajouterSource, oublierAjout, useAjout } from '../lancement/attente.ts';
import { ExamenSource, useExamen } from '../lancement/ExamenSource.tsx';

/** La fenêtre d'ajout d'un dossier, avec ce que Régie y trouve. */
export function AjoutDossier({ lieu, quandFerme }: { lieu: string; quandFerme: () => void }) {
	const examen = useExamen(lieu);
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const [erreur, setErreur] = useState<string | null>(null);
	const { pret, decoupe, ignores, usage } = examen;
	const ajouter = async () => {
		setErreur(null);
		try {
			const bilan = await agir({ type: 'ajouter_source', lieu, nom: pret!.nom, decoupe, ignores, usage });
			// Un autre dossier choisi dans le menu cacherait ces vidéos.
			if (usage === 'videos') choisirDossier(null);
			dire(usage === 'sons' ? sonsAjoutes(pret!.sons_seuls) : videosAjoutees(bilan.ajoutees));
			quandFerme();
		} catch (cause) {
			setErreur(enErreur(cause).message);
		}
	};
	return (
		<Feuille large titre={AJOUTER_DOSSIER} quandFerme={quandFerme} actions={pret && <Bouton genre="fort" enCours={enCours} onClick={ajouter}>{AJOUTER_DOSSIER}</Bouton>}>
			{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
			<ExamenSource examen={examen} />
		</Feuille>
	);
}

/** Choisir un dossier, puis voir ce qu'il contient avant de l'ajouter. Dans l'exemple, Régie n'en prend aucun : le bouton n'y est pas. */
export function BoutonAjout() {
	const exemple = useLecture({ type: 'demarrage' }).donnees?.atelier?.exemple;
	const plateforme = usePlateforme();
	const dire = useAvis();
	const [lieu, setLieu] = useState<string | null>(null);
	const choisir = () => plateforme.choisirDossier().then(setLieu, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	if (exemple) {
		return null;
	}
	return (
		<>
			<Bouton icone={FolderPlus} onClick={() => void choisir()}>{AJOUTER}</Bouton>
			{lieu !== null && <AjoutDossier key={lieu} lieu={lieu} quandFerme={() => setLieu(null)} />}
		</>
	);
}

function AjoutRate() {
	const plateforme = usePlateforme();
	const ajout = useAjout();
	if (ajout === null || ajout.erreur === null) return null;
	return (
		<Feuille titre={AJOUT_RATE} quandFerme={oublierAjout} actions={<><Bouton onClick={oublierAjout}>{PLUS_TARD}</Bouton><Bouton genre="fort" onClick={() => void ajouterSource(plateforme, ajout.source)}>{REESSAYER}</Bouton></>}>
			<p className="chemin">{ajout.source.lieu}</p>
			<p role="alert">{fr(ajout.erreur)}</p>
		</Feuille>
	);
}

export function Depot() {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const ajouterElements = useAjouter();
	const [tombes, setTombes] = useState<Tombe[] | 'examen' | null>(null);
	const [dossier, setDossier] = useState<string | null>(null);
	/** Change à chaque dépôt et à chaque fermeture : une réponse d'avant n'est plus attendue. */
	const examen = useRef(0);

	useEffect(() => plateforme.quandDepot((lieux) => {
		// Le seul endroit qui décide : la boîte à outils ou la bibliothèque quand on la regarde, la couverture quand son volet est ouvert, le montage ouvert, les vidéos partout ailleurs.
		if (lireRoute(location.hash).chemin === 'outils') return void ajouterAuxOutils(lieux.map((lieu) => ({ type: 'lieu', lieu })), dire);
		const rayon = rayonDe(lireRoute(location.hash).chemin);
		if (rayon !== undefined) return void ajouterElements(rayon, lieux);
		if (pourLaCouverture(lieux) || pourLeMontage(lieux)) return;
		const celui = ++examen.current;
		setTombes('examen');
		plateforme.agir({ type: 'examiner_depot', lieux }).then((trouves) => {
			if (celui !== examen.current) return;
			const [seul] = trouves;
			// Un seul fichier déjà connu, ou un seul dossier : la suite ne fait pas de doute.
			if (trouves.length === 1 && seul.type === 'connu' && seul.video !== null) { setTombes(null); return aller(lienVideo(seul.video)); }
			if (trouves.length === 1 && seul.type === 'dossier') { setTombes(null); return setDossier(seul.lieu); }
			setTombes(trouves.length === 0 ? null : trouves);
		}, (cause: unknown) => {
			if (celui !== examen.current) return;
			setTombes(null);
			dire(enErreur(cause).message, { erreur: true });
		});
	}), [plateforme, dire, ajouterElements]);

	const fermer = () => { examen.current += 1; setTombes(null); };
	const ailleurs = Array.isArray(tombes) ? tombes.filter((un) => un.type === 'ailleurs') : [];
	const copier = async () => {
		try {
			const bilan = await agir({ type: 'copier_dans_atelier', lieux: ailleurs.map(({ lieu }) => lieu) });
			// Un autre dossier choisi dans le menu cacherait ces vidéos.
			choisirDossier(null);
			dire(videosAjoutees(bilan.ajoutees));
			fermer();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};

	return (
		<>
			<AjoutRate />
			<FichiersRefuses />
			{dossier !== null && <AjoutDossier key={dossier} lieu={dossier} quandFerme={() => setDossier(null)} />}
			{tombes !== null && (
				<Feuille titre={DEPOSEE} quandFerme={fermer} actions={ailleurs.length > 0 && (
					<>
						<Bouton onClick={() => { fermer(); setDossier(ailleurs[0].dossier); }}>{AJOUTER_SON_DOSSIER}</Bouton>
						<Bouton genre="fort" enCours={enCours} onClick={copier}>{COPIER}</Bouton>
					</>
				)}>
					{tombes === 'examen' ? <p role="status">{EXAMEN_DEPOT}</p> : (
						<>
							{ailleurs.length > 0 && <p>{fr(AILLEURS)}</p>}
							<ul className="deposes">
								{tombes.slice(0, 8).map((un) => (
									<li key={un.type === 'connu' ? un.nom : un.lieu}>
										<b className="coupe">{un.nom}</b>
										{un.type === 'connu' && (un.video === null ? <span className="discret petit">{fr(DEJA_SUIVI)}</span> : <Bouton genre="lien" onClick={() => { fermer(); aller(lienVideo(un.video!)); }}>{OUVRIR_COURT}</Bouton>)}
										{un.type === 'dossier' && <Bouton genre="lien" onClick={() => { fermer(); setDossier(un.lieu); }}>{AJOUTER_DOSSIER}</Bouton>}
									</li>
								))}
							</ul>
							{tombes.length > 8 && <p className="discret petit">{etAutres(tombes.length - 8)}</p>}
						</>
					)}
				</Feuille>
			)}
		</>
	);
}
