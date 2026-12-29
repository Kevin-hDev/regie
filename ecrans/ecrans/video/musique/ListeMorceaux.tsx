// La bibliothèque dans le volet Musique : un clic fait entendre un morceau, « + » ou un double-clic le prend.
import { lieu } from '../../../langue/dire.ts';
import { Check, Music, Pause, Play, Plus } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import { Recherche } from '../../../composants/Champ.tsx';
import { Infobulle } from '../../../composants/Infobulle.tsx';
import { useLignes } from '../../../composants/useLignes.ts';
import { Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import { usePlateforme } from '../../../plateforme/contexte.tsx';
import type { ElementVu } from '../../../plateforme/contrat/ElementVu.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { SonTrouve } from '../../../plateforme/contrat/SonTrouve.ts';
import { useEcoute } from '../../../son/useEcoute.ts';
import { contient, fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/musique.ts';
import { SonsTrouves } from '../../bibliotheque/SonsTrouves.tsx';
import { useSonsTrouves } from '../../bibliotheque/useSonsTrouves.ts';
import { horloge } from '../../../textes/temps.ts';
import type { PriseVideo } from './usePrise.ts';

type Props = {
	lecteur: Lecteur; prise: PriseVideo; nomDePrise: (titre: string) => string;
	/** Le morceau en train d'être remplacé : il ne se met pas à sa propre place. */ sauf: Id | null; /** Ceux déjà cochés, quand on dit ce qu'on entend dans la vidéo. */ coches: Id[] | null;
};

export function ListeMorceaux({ lecteur, prise, nomDePrise, sauf, coches }: Props) {
	const plateforme = usePlateforme();
	const { donnees, etat: lecture, reessayer } = useLecture({ type: 'bibliotheque' });
	const [mots, setMots] = useState('');
	const [ecoute, setEcoute] = useState<Id | null>(null);
	const [enVue, setEnVue] = useState<number | null>(null);
	const zone = useRef<HTMLUListElement>(null);
	const { etat, jouer, arreter, branchements } = useEcoute();
	const sons = (donnees ?? []).filter(({ rayon }) => rayon !== 'image');
	const visibles = sons.filter(({ titre, auteur }) => contient(`${titre} ${auteur ?? ''}`, mots)).sort((a, b) => a.titre.localeCompare(b.titre, lieu()));
	const { total, lignes } = useLignes(zone, visibles.length, enVue);
	const trouves = useSonsTrouves(null, mots);
	const prendreTrouve = async (son: SonTrouve) => {
		arreter();
		const ligne = document.activeElement?.closest('li');
		const rendre = ligne && garderClavier(ligne, chezLesVoisines(ligne, '.ligne-musique'));
		if (await prise.prendreTrouve(son)) requestAnimationFrame(() => rendre?.());
	};

	// Un seul son à la fois : la vidéo qui part arrête le morceau, et l'inverse.
	useEffect(() => { if (lecteur.lecture) arreter(); }, [lecteur.lecture]);
	// Une recherche peut emporter la ligne qui joue, et son bouton Pause avec elle.
	const cachee = !visibles.some(({ id }) => id === ecoute);
	useEffect(() => { if (cachee) arreter(); }, [cachee]);
	const ecouter = ({ id, adresse }: ElementVu) => {
		if (adresse === null) return;
		setEcoute(id);
		lecteur.pause();
		jouer(plateforme.media(adresse));
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const sens = { ArrowDown: 0, ArrowUp: 1 }[evenement.key];
		const bouton = (evenement.target as Element).closest('button');
		if (sens === undefined || bouton === null || evenement.metaKey || evenement.ctrlKey || evenement.altKey) return;
		evenement.preventDefault();
		const cible = ['ecouter', 'ligne-musique', 'prendre'].find((nom) => bouton.classList.contains(nom));
		(chezLesVoisines(bouton.closest('li')!, `.${cible}`)[sens] ?? chezLesVoisines(bouton.closest('li')!, '.ligne-musique')[sens])?.focus();
	};

	const ligne = (element: ElementVu) => {
		const { id, titre, auteur, adresse, mesures } = element;
		const joue = ecoute === id && etat.lecture;
		const coche = coches?.includes(id) ?? false;
		const souci = adresse === null ? T.SANS_FICHIER : ecoute === id && etat.panne ? T.ILLISIBLE : null;
		const pris = () => { arreter(); prise.prendre(id); };
		const prenable = id !== sauf && (adresse !== null || coches !== null);
		return (
			<>
				<Infobulle texte={T.ecouter(titre, joue)}>
					<button type="button" className="rond ecouter" aria-label={fr(T.ecouter(titre, joue))} aria-disabled={adresse === null || undefined} onClick={joue ? arreter : () => ecouter(element)}>
						{joue ? <Pause className="icone" aria-hidden /> : <><Music className="icone repos" aria-hidden /><Play className="icone survole" aria-hidden /></>}
					</button>
				</Infobulle>
				{/* Recliquer pendant l'écoute ne fait rien : un double-clic ne doit ni la relancer ni la couper. */}
				<button type="button" className="ligne-musique" data-joue={joue || undefined} onClick={joue ? undefined : () => ecouter(element)} onDoubleClick={prenable && !coche ? pris : undefined}>
					<span className="nom">
						<Infobulle texte={titre} siCoupe><span className="coupe">{fr(titre)}</span></Infobulle>
						{souci !== null ? <span className="souci coupe">{fr(souci)}</span> : auteur && <span className="discret coupe">{fr(auteur)}</span>}
					</span>
					{mesures !== null && <span className="discret">{horloge(mesures.duree_s)}</span>}
				</button>
				{prenable && <BoutonIcone className="prendre" icone={coche ? Check : Plus} nom={coches === null ? nomDePrise(titre) : T.dejaDedans(titre)} aria-pressed={coches === null ? undefined : coche} onClick={pris} />}
			</>
		);
	};

	return (
		<>
			<div className="chercher"><Recherche nom={T.RECHERCHER} valeur={mots} quand={setMots} /></div>
			<audio {...branchements} />
			<ul ref={zone} className="morceaux" aria-label={T.BIBLIOTHEQUE} style={{ height: total }} onKeyDown={surTouche} onBlur={() => setEnVue(null)}>
				{lignes.map(({ rang, haut }) => visibles[rang] && <li key={visibles[rang].id} aria-setsize={visibles.length} aria-posinset={rang + 1} style={{ top: haut }} onFocus={() => setEnVue(rang)}>{ligne(visibles[rang])}</li>)}
			</ul>
			<Zone etat={lecture} vide={visibles.length === 0} siVide={trouves.sons.length === 0 && (sons.length === 0 ? T.VIDE : T.AUCUN)} reessayer={reessayer}>{null}</Zone>
			<SonsTrouves trouves={trouves} avantEcoute={lecteur.pause} silence={lecteur.lecture} quandPrendre={(son) => void prendreTrouve(son)}
				gestes={(son) => <BoutonIcone className="prendre" icone={Plus} nom={nomDePrise(son.titre)} aria-busy={prise.enPrise(son) || undefined} onClick={() => void prendreTrouve(son)} />} />
		</>
	);
}
