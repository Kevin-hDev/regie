// « Dans tes dossiers » : un clic fait entendre un son et n'ajoute jamais ; ajouter a son bouton, que l'écran fournit.
import { Music, Pause, Play } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { chezLesVoisines, useRelais } from '../../composants/clavier.ts';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { useLignes } from '../../composants/useLignes.ts';
import { Bandeau } from '../../composants/Zone.tsx';
import { useEspace } from '../../lecteur/useEspace.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import { useEcoute } from '../../son/useEcoute.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { ILLISIBLE, ecouter } from '../../textes/musique.ts';
import { ABSENT } from '../../textes/reglages.ts';
import { DANS_TES_DOSSIERS, LECTURE_DOSSIERS, SONS_TRONQUES, VOIR_LA_SUITE } from '../../textes/sons.ts';
import { horloge } from '../../textes/temps.ts';
import type { Trouves } from './useSonsTrouves.ts';
import '../video/musique/musique.css';
import './sons.css';

const cleDe = ({ source, chemin }: SonTrouve): string => `${source}/${chemin}`;

type Props = {
	trouves: Trouves; gestes: (son: SonTrouve) => ReactNode;
	/** La vidéo à côté : elle s'arrête quand un son part, et le son quand elle part. */ avantEcoute?: () => void; silence?: boolean;
	/** Au double-clic. Absent, il ne fait rien de plus qu'un clic. */ quandPrendre?: (son: SonTrouve) => void;
	/** Rien d'autre à l'écran n'écoute Espace : le son lancé ici le prend. */ espace?: boolean;
};

function Espace({ basculer }: { basculer: () => void }) {
	useEspace(basculer);
	return null;
}

export function SonsTrouves({ trouves: { sons, total, tronque, enLecture, erreur, visible, suite, suiteEnCours, reessayer }, gestes, avantEcoute, silence = false, quandPrendre, espace = false }: Props) {
	const plateforme = usePlateforme();
	const [ecoute, setEcoute] = useState<string | null>(null);
	const { etat, jouer, arreter, branchements } = useEcoute();
	useEffect(() => { if (silence) arreter(); }, [silence]);
	// Ajouté ou écarté par la recherche, le son qui joue n'a plus de bouton pour l'arrêter.
	const cache = !sons.some((son) => cleDe(son) === ecoute);
	useEffect(() => { if (cache) arreter(); }, [cache]);

	const zone = useRef<HTMLUListElement>(null);
	const [enVue, setEnVue] = useState<number | null>(null);
	const { total: hauteur, lignes } = useLignes(zone, sons.length, enVue);
	// « Voir la suite » part avec la dernière page : le clavier passe au premier des sons arrivés.
	const relais = useRelais(zone, `li[aria-posinset="${(enVue ?? 0) + 1}"] .ligne-musique`);

	const lancer = (son: SonTrouve) => {
		if (son.adresse === null) return;
		setEcoute(cleDe(son));
		avantEcoute?.();
		jouer(plateforme.media(son.adresse));
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const sens = { ArrowDown: 0, ArrowUp: 1 }[evenement.key];
		const bouton = (evenement.target as Element).closest('button');
		if (sens === undefined || bouton === null || evenement.metaKey || evenement.ctrlKey || evenement.altKey || bouton.closest('[popover]') !== null) return;
		evenement.preventDefault();
		const cible = bouton.classList.contains('ecouter') ? '.ecouter' : '.ligne-musique';
		chezLesVoisines(bouton.closest('li')!, cible)[sens]?.focus();
	};

	const action = <Bouton onClick={reessayer}>{REESSAYER}</Bouton>;
	const ligne = (son: SonTrouve) => {
		const joue = ecoute === cleDe(son) && etat.lecture;
		const souci = son.adresse === null ? ABSENT : ecoute === cleDe(son) && etat.panne ? ILLISIBLE : null;
		return (
			<>
				<Infobulle texte={ecouter(son.titre, joue)}>
					<button type="button" className="rond ecouter" aria-label={fr(ecouter(son.titre, joue))} aria-disabled={son.adresse === null || undefined} onClick={joue ? arreter : () => lancer(son)}>
						{joue ? <Pause className="icone" aria-hidden /> : <><Music className="icone repos" aria-hidden /><Play className="icone survole" aria-hidden /></>}
					</button>
				</Infobulle>
				<button type="button" className="ligne-musique" data-joue={joue || undefined} onClick={joue ? undefined : () => lancer(son)} onDoubleClick={quandPrendre && (() => { arreter(); quandPrendre(son); })}>
					<span className="nom">
						<Infobulle texte={son.titre} siCoupe><span className="coupe">{son.titre}</span></Infobulle>
						{souci !== null ? <span className="souci coupe">{fr(souci)}</span> : <span className="discret coupe">{son.dossier}</span>}
					</span>
					{son.mesures !== null && <span className="discret">{horloge(son.mesures.duree_s)}</span>}
				</button>
				<span className="gestes-son">{gestes(son)}</span>
			</>
		);
	};

	return (
		<>
			{/* Hors de la section, qui peut partir pendant l'écoute ; et sans l'instant, que rien n'affiche ici : il redessinerait la liste plusieurs fois par seconde. */}
			<audio {...branchements} onTimeUpdate={undefined} />
			{espace && !cache && <Espace basculer={etat.lecture ? arreter : () => jouer()} />}
			{visible && (
				<section className="sons-trouves" aria-label={fr(DANS_TES_DOSSIERS)}>
					<h2>{fr(DANS_TES_DOSSIERS)}{total > 0 && <span className="discret">{total}</span>}</h2>
					{enLecture && <p className="discret petit" role="status">{fr(LECTURE_DOSSIERS)}</p>}
					<ul ref={zone} className="morceaux" style={{ height: hauteur }} onKeyDown={surTouche} onBlur={() => setEnVue(null)}>
						{lignes.map(({ rang, haut }) => sons[rang] && <li key={cleDe(sons[rang])} aria-setsize={sons.length} aria-posinset={rang + 1} style={{ top: haut }} onFocus={() => setEnVue(rang)}>{ligne(sons[rang])}</li>)}
					</ul>
					{erreur && <Bandeau texte={erreur.message} action={action} />}
					{suite && <Bouton genre="lien" enCours={suiteEnCours} {...relais} onClick={() => { setEnVue(sons.length); suite(); }}>{VOIR_LA_SUITE}</Bouton>}
					{tronque && <p className="discret petit">{fr(SONS_TRONQUES)}</p>}
				</section>
			)}
		</>
	);
}
