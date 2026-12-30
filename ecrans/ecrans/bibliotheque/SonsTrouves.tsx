// « Dans tes dossiers », la liste seule : l'écoute et ce qu'un clic fait sont à l'écran qui la montre. Aucun clic n'ajoute.
import { Music, Pause, Play } from 'lucide-react';
import { useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { chezLesVoisines, useRelais } from '../../composants/clavier.ts';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { useLignes } from '../../composants/useLignes.ts';
import { Bandeau } from '../../composants/Zone.tsx';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { ILLISIBLE, ecouter } from '../../textes/musique.ts';
import { ABSENT } from '../../textes/reglages.ts';
import { DANS_TES_DOSSIERS, LECTURE_DOSSIERS, SONS_TRONQUES, VOIR_LA_SUITE } from '../../textes/sons.ts';
import { horloge } from '../../textes/temps.ts';
import { SonsRetires } from './SonsRetires.tsx';
import { cleSon, type Trouves } from './useSonsTrouves.ts';
import '../video/musique/musique.css';
import './sons.css';

type Props = {
	trouves: Trouves; gestes: (son: SonTrouve) => ReactNode;
	/** La clé du son choisi ; `lecture` et `panne` parlent de lui. */ choisi: string | null; lecture: boolean; panne: boolean;
	/** auClavier : Entrée, là où un clic à la souris ne dit pas la même chose. */ choisir: (son: SonTrouve, auClavier: boolean) => void;
	basculer: (son: SonTrouve) => void; quandOuvrir: (son: SonTrouve) => void;
	/** La touche Suppr sur une ligne, là où l'écran le permet. */ retirer?: (son: SonTrouve) => void;
};

export function SonsTrouves({ trouves: { sons, total, tronque, enLecture, erreur, retires, visible, suite, suiteEnCours, reessayer }, gestes, choisi, lecture, panne, choisir, basculer, quandOuvrir, retirer }: Props) {
	const zone = useRef<HTMLUListElement>(null);
	const [enVue, setEnVue] = useState<number | null>(null);
	const { total: hauteur, lignes } = useLignes(zone, sons.length, enVue);
	// « Voir la suite » part avec la dernière page : le clavier passe au premier des sons arrivés.
	const relais = useRelais(zone, `li[aria-posinset="${(enVue ?? 0) + 1}"] .ligne-musique`);

	const surTouche = (evenement: KeyboardEvent) => {
		const { key, metaKey, ctrlKey, altKey, repeat } = evenement;
		// Touche maintenue : elle viderait la liste.
		if (retirer && (key === 'Delete' || key === 'Backspace') && !metaKey && !ctrlKey && !altKey && !repeat) {
			const rang = Number((evenement.target as Element).closest('li')?.getAttribute('aria-posinset'));
			const son = sons[rang - 1];
			if (son && (evenement.target as Element).closest('[popover]') === null) {
				evenement.preventDefault();
				retirer(son);
			}
			return;
		}
		const sens = { ArrowDown: 0, ArrowUp: 1 }[evenement.key];
		const bouton = (evenement.target as Element).closest('button');
		if (sens === undefined || bouton === null || evenement.metaKey || evenement.ctrlKey || evenement.altKey || bouton.closest('[popover]') !== null) return;
		evenement.preventDefault();
		const cible = bouton.classList.contains('ecouter') ? '.ecouter' : '.ligne-musique';
		chezLesVoisines(bouton.closest('li')!, cible)[sens]?.focus();
	};

	const action = <Bouton onClick={reessayer}>{REESSAYER}</Bouton>;
	const ligne = (son: SonTrouve) => {
		const lui = choisi === cleSon(son);
		const joue = lui && lecture;
		const souci = son.adresse === null ? ABSENT : lui && panne ? ILLISIBLE : null;
		return (
			<>
				<Infobulle texte={ecouter(son.titre, joue)}>
					<button type="button" className="rond ecouter" aria-label={fr(ecouter(son.titre, joue))} aria-disabled={son.adresse === null || undefined} onClick={() => basculer(son)}>
						{joue ? <Pause className="icone" aria-hidden /> : <><Music className="icone repos" aria-hidden /><Play className="icone survole" aria-hidden /></>}
					</button>
				</Infobulle>
				<button type="button" className="ligne-musique" aria-current={lui || undefined} data-joue={joue || undefined} onClick={({ detail }) => choisir(son, detail === 0)} onDoubleClick={() => quandOuvrir(son)}>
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
			{visible && (
				<section className="sons-trouves" aria-label={fr(DANS_TES_DOSSIERS)}>
					<h2>{fr(DANS_TES_DOSSIERS)}{total > 0 && <span className="discret">{total}</span>}</h2>
					{enLecture && <p className="discret petit" role="status">{fr(LECTURE_DOSSIERS)}</p>}
					<ul ref={zone} className="morceaux" style={{ height: hauteur }} onKeyDown={surTouche} onBlur={() => setEnVue(null)}>
						{lignes.map(({ rang, haut }) => sons[rang] && <li key={cleSon(sons[rang])} data-vif={choisi === cleSon(sons[rang]) || undefined} aria-setsize={sons.length} aria-posinset={rang + 1} style={{ top: haut }} onFocus={() => setEnVue(rang)}>{ligne(sons[rang])}</li>)}
					</ul>
					{erreur && <Bandeau texte={erreur.message} action={action} />}
					{suite && <Bouton genre="lien" enCours={suiteEnCours} {...relais} onClick={() => { setEnVue(sons.length); suite(); }}>{VOIR_LA_SUITE}</Bouton>}
					{tronque && <p className="discret petit">{fr(SONS_TRONQUES)}</p>}
					<SonsRetires retires={retires} />
				</section>
			)}
		</>
	);
}
