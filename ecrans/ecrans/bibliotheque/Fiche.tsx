// Tout ce que Régie sait d'un élément. Le haut vient de la liste, déjà là ; le reste se lit quand le choix se pose.
import { useId, useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import { lienVideo } from '../../coquille/route.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ElementDetail } from '../../plateforme/contrat/ElementDetail.ts';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { VideoLiee } from '../../plateforme/contrat/VideoLiee.ts';
import { Ecoute } from '../../son/Ecoute.tsx';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { Alertes } from './Alertes.tsx';
import { aCompleter, type Manque } from './alertes.ts';
import { ChampSurPlace } from './ChampSurPlace.tsx';
import { Credit } from './Credit.tsx';
import { Details } from './Details.tsx';
import { Etiquettes } from './Etiquettes.tsx';
import { Portrait } from './Portrait.tsx';
import { Preuves, useAjoutPreuves } from './Preuves.tsx';
import { Reclamations } from './Reclamations.tsx';

type Ouvert = Manque | 'titre';
type Props = { vu: ElementVu; /** Faux pendant que le choix file d'un élément à l'autre. */ pose: boolean; quandRetirer: () => void };

export function LiensVideos({ videos }: { videos: VideoLiee[] }) {
	return <ul className="ou-il-sert">{videos.map(({ id, titre }) => <li key={id}><a href={lienVideo(id)}>{fr(titre)}</a></li>)}</ul>;
}

function ANoter({ detail: { vu, element }, ouvrir }: { detail: ElementDetail; ouvrir: (quoi: Manque) => void }) {
	const id = useId();
	const preuves = useAjoutPreuves(element.id);
	const manques = aCompleter(element, vu.alertes);
	if (manques.length === 0) return null;
	return (
		<section aria-labelledby={id}>
			<h3 id={id}>{fr(T.IL_MANQUE)}</h3>
			<div className="gestes">
				{manques.map((quoi) => <Bouton key={quoi} enCours={quoi === 'preuve' && preuves.enCours} onClick={() => (quoi === 'preuve' ? void preuves.ajouter() : ouvrir(quoi))}>{T.COMPLETER[quoi]}</Bouton>)}
			</div>
		</section>
	);
}

function Suite({ detail, taille, ouvert, ouvrir, quandRetirer }: { detail: ElementDetail; taille: string | null; ouvert: Ouvert | null; ouvrir: (quoi: Ouvert, oui: boolean) => void; quandRetirer: () => void }) {
	const id = useId();
	return (
		<>
			<ANoter detail={detail} ouvrir={(quoi) => ouvrir(quoi, true)} />
			<Details detail={detail} taille={taille} ouvert={ouvert} ouvrir={ouvrir} />
			<section aria-labelledby={id}>
				<h3 id={id}>{fr(T.OU_IL_SERT)}</h3>
				{detail.videos.length === 0 ? <p className="discret">{fr(T.NULLE_PART)}</p> : <LiensVideos videos={detail.videos} />}
			</section>
			<Etiquettes element={detail.element.id} etiquettes={detail.element.etiquettes} />
			<Credit detail={detail} />
			<Preuves detail={detail} />
			<Reclamations detail={detail} />
			<div className="gestes"><Bouton onClick={quandRetirer}>{T.RETIRER}</Bouton></div>
		</>
	);
}

export function Fiche({ vu, pose, quandRetirer }: Props) {
	const zone = useRef<HTMLDivElement>(null);
	useRetourDansEcran(zone);
	const plateforme = usePlateforme();
	const { donnees: detail, etat, reessayer } = useLecture({ type: 'element', element: vu.id }, { actif: pose });
	const [ouvert, setOuvert] = useState<Ouvert | null>(null);
	const [taille, setTaille] = useState<string | null>(null);
	/** Fermer ne ferme que le sien : un autre champ a pu s'ouvrir pendant que celui-ci s'enregistrait. */
	const ouvrir = (quoi: Ouvert, oui: boolean) => setOuvert((actuel) => (oui ? quoi : actuel === quoi ? null : actuel));
	const { titre, auteur } = detail?.element ?? vu;
	const adresse = vu.adresse === null ? null : plateforme.media(vu.adresse);
	return (
		<div ref={zone} className="fiche-element">
			<div>
				<ChampSurPlace element={vu.id} champ="titre" valeur={titre} ouvert={ouvert === 'titre'} quand={(oui) => ouvrir('titre', oui)}><h2>{fr(titre)}</h2></ChampSurPlace>
				<ChampSurPlace element={vu.id} champ="auteur" valeur={auteur} ouvert={ouvert === 'auteur'} quand={(oui) => ouvrir('auteur', oui)}><p className="discret">{fr(auteur === '' ? T.SANS_AUTEUR : auteur)}</p></ChampSurPlace>
			</div>
			{vu.rayon === 'image'
				? <Portrait adresse={adresse} titre={titre} quandLue={(largeur, hauteur) => setTaille(T.dimensions(largeur, hauteur))} />
				: adresse === null ? <p className="discret">{fr(T.SON_ILLISIBLE)}</p> : <Ecoute adresse={adresse} dureeS={vu.mesures?.duree_s ?? null} titre={titre} />}
			<Alertes alertes={detail?.vu.alertes ?? vu.alertes} />
			<Zone etat={etat} vide={detail === undefined} siVide={null} reessayer={reessayer}>
				{detail && <Suite detail={detail} taille={taille} ouvert={ouvert} ouvrir={ouvrir} quandRetirer={quandRetirer} />}
			</Zone>
		</div>
	);
}
