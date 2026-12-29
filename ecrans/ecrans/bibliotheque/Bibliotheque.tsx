// Musiques, Bruitages, Images : la liste d'un rayon à gauche, la fiche de l'élément choisi à droite.
import { useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { useAvis, useBasOccupe } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Liste } from '../../composants/Liste.tsx';
import { Poignee } from '../../composants/Poignee.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { entrerDansEcran } from '../../coquille/entrer.ts';
import { noterParametres, useRoute } from '../../coquille/route.ts';
import { useEtroit } from '../../coquille/useEtroit.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { Ecoute } from '../../son/Ecoute.tsx';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { RETIRER_FILTRES } from '../../textes/videos.ts';
import { BoutonAjouter } from './Ajouter.tsx';
import { useChoix } from './choix.ts';
import { Fiche } from './Fiche.tsx';
import { lireFiltres, nombreDeFiltres, SANS_FILTRE } from './filtres.ts';
import { CarteElement, LigneElement } from './LigneElement.tsx';
import { MenuFiltres, MenuTri } from './Menus.tsx';
import { PrendreSon } from './PrendreSon.tsx';
import { RetraitRefuse } from './RetraitRefuse.tsx';
import { SonsTrouves } from './SonsTrouves.tsx';
import { useSonsTrouves } from './useSonsTrouves.ts';
import { useVisibles } from './visibles.ts';
import './bibliotheque.css';

const RIEN: ElementVu[] = [];

/** Fenêtre étroite : la fiche est fermée, et l'écoute reste sous la liste. */
function BarreEcoute({ element: { titre, mesures }, adresse }: { element: ElementVu; adresse: string }) {
	const barre = useRef<HTMLDivElement>(null);
	useBasOccupe(barre, 'var(--onglets-bas)');
	return <div ref={barre} className="barre-ecoute"><b className="coupe">{fr(titre)}</b><Ecoute adresse={adresse} dureeS={mesures?.duree_s ?? null} titre={titre} /></div>;
}

export function Bibliotheque({ rayon }: { rayon: Rayon }) {
	const mots = T.RAYONS[rayon];
	const plateforme = usePlateforme();
	const etroit = useEtroit();
	const lues = useLecture({ type: 'bibliotheque' });
	const tous = lues.donnees ?? RIEN;
	const { parametres } = useRoute();
	const { choisi: voulu, pose, choisir } = useChoix(parametres.get('element'));
	parametres.delete('element');
	const reglages = parametres.toString();
	const filtres = useMemo(() => lireFiltres(new URLSearchParams(reglages)), [reglages]);
	const { visibles, vu } = useVisibles(tous, rayon, filtres, voulu);
	// Un son trouvé n'a ni licence ni étiquette : sous un de ces filtres, la section se tait.
	const trouves = useSonsTrouves(rayon, filtres.mots, rayon !== 'image' && nombreDeFiltres(filtres) === 0);
	// Un lien mène à la fiche : étroite, la fenêtre l'ouvre par-dessus la liste.
	const [ouverte, setOuverte] = useState(etroit && voulu !== null);
	const [refus, setRefus] = useState<{ element: string; message: string } | null>(null);
	const gauche = useRef<HTMLDivElement>(null);
	const fiche = useRef<HTMLElement>(null);
	const montre = useRef(vu?.id);
	montre.current = vu?.id;
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const versListe = () => { entrerDansEcran(gauche.current!.closest('main')!.parentElement!); };

	const retirer = async () => {
		if (vu === undefined || enCours) return;
		const rang = visibles.indexOf(vu);
		const voisin = visibles[rang + 1] ?? visibles[rang - 1];
		try {
			const fait = await agir({ type: 'retirer_elements', elements: [vu.id] });
			direAvecAnnuler(T.retire(vu.titre), fait);
			// Un autre choisi pendant l'attente, ou un autre écran ouvert : on n'y touche pas.
			if (gauche.current === null || montre.current !== vu.id) return;
			setOuverte(false);
			if (voisin) choisir(voisin.id);
			requestAnimationFrame(versListe);
		} catch (cause) {
			const { message } = enErreur(cause);
			if (vu.videos > 0) setRefus({ element: vu.id, message });
			else dire(message, { erreur: true });
		}
	};
	const ouvrir = (id: string) => {
		choisir(id);
		if (etroit) setOuverte(true);
		else fiche.current?.querySelector('button')?.focus();
	};
	const surListe = (evenement: KeyboardEvent) => {
		const { key, metaKey, ctrlKey, altKey, repeat, target } = evenement;
		// Touche maintenue : elle viderait la bibliothèque.
		if ((key !== 'Delete' && key !== 'Backspace') || metaKey || ctrlKey || altKey || repeat || !(target as Element).matches('[role="option"]')) return;
		evenement.preventDefault();
		void retirer();
	};
	const surFiche = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'Escape' || evenement.defaultPrevented || (evenement.target as Element).closest('dialog, [popover]') !== null) return;
		versListe();
	};

	const filtre = filtres.mots !== '' || nombreDeFiltres(filtres) > 0;
	const adresse = vu?.adresse == null ? null : plateforme.media(vu.adresse);
	const contenu = vu && <Fiche key={vu.id} vu={vu} pose={pose} quandRetirer={() => void retirer()} />;
	return (
		<Ecran titre={mots.titre} sousTitre={lues.donnees && mots.nombre(visibles.length)} className="bibliotheque" outils={(
			<>
				<BoutonAjouter rayon={rayon} />
				<MenuFiltres filtres={filtres} elements={tous} rayon={rayon} />
				<MenuTri tri={filtres.tri} rayon={rayon} />
				<Recherche nom={mots.rechercher} valeur={filtres.mots} quand={(q) => noterParametres({ q })} />
			</>
		)}>
			<div ref={gauche} className={trouves.visible ? 'gauche avec-trouves defile' : 'gauche'} onKeyDown={surListe}>
				<Zone etat={lues.etat} vide={visibles.length === 0} reessayer={lues.reessayer} siVide={filtre
					// Trouvé dans les dossiers : « Rien ne correspond » serait faux.
					? trouves.sons.length === 0 && <Message texte={T.VIDE_FILTRE} action={<Bouton onClick={() => noterParametres(SANS_FILTRE)}>{RETIRER_FILTRES}</Bouton>} />
					: <Message texte={mots.vide} action={<BoutonAjouter rayon={rayon} genre="fort" />} />}>
					<Liste nom={mots.titre} defile={!trouves.visible} grille={rayon === 'image'} elements={visibles} cle={({ id }) => id} choisi={vu?.id ?? null} quandChoisi={choisir} quandOuvrir={ouvrir} ouvrirAuClic={etroit}
						rendu={(element) => (rayon === 'image' ? <CarteElement element={element} /> : <LigneElement element={element} />)} />
				</Zone>
				<SonsTrouves trouves={trouves} espace={adresse === null} gestes={(son) => <PrendreSon son={son} rayon={rayon} />} />
				{etroit && !ouverte && vu && adresse !== null && rayon !== 'image' && <BarreEcoute key={vu.id} element={vu} adresse={adresse} />}
			</div>
			{contenu && !etroit && <aside ref={fiche} className="fiche defile detail" aria-label={fr(mots.choisi)} onKeyDown={surFiche}>{contenu}</aside>}
			{contenu && !etroit && <Poignee nom={T.LARGEUR_FICHE} garde="fiche" variable="--inspecteur" zone=".fiche" vers="gauche" min={240} max={560} />}
			{contenu && etroit && ouverte && <Feuille titre={mots.choisi} quandFerme={() => setOuverte(false)}>{contenu}</Feuille>}
			{refus && <RetraitRefuse {...refus} quandFerme={() => setRefus(null)} />}
		</Ecran>
	);
}
