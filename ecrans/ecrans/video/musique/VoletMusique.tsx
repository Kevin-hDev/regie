// Le volet Musique : la bibliothèque, les réglages du morceau choisi, ou ce qu'il faut savoir avant de poser. Une chose à la fois.
import { ArrowLeft, Replace, TriangleAlert } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { Bouton, BoutonIcone } from '../../../composants/Bouton.tsx';
import { Copier } from '../../../composants/Copier.tsx';
import type { Lecteur } from '../../../lecteur/useLecteur.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { EtatMelange } from '../../../son/useMelange.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/musique.ts';
import { ajouter, nouvelId, remplacer, trouver, type Cadre } from '../pistes/montage.ts';
import { aSavoir } from './avant.ts';
import { Choix } from './Choix.tsx';
import { ListeMorceaux } from './ListeMorceaux.tsx';
import { Pied, PREMIER_BOUTON } from './Pied.tsx';
import { ReglagesPartie } from './ReglagesPartie.tsx';
import type { MusiqueVideo } from './useMusique.ts';
import type { PoseVideo } from './usePose.ts';
import './musique.css';

type Props = { musique: MusiqueVideo; pose: PoseVideo; cadre: Cadre; /** L'écoute d'un morceau et la vidéo ne jouent jamais ensemble. */ lecteur: Lecteur; supprimer: () => void; etatMelange: EtatMelange; reessayer: () => void };

export function VoletMusique({ musique, pose, cadre, lecteur, supprimer, etatMelange, reessayer }: Props) {
	const { choix, deja, pistes, morceaux, vue, choisi, remplace, setRemplace, faire } = musique;
	const racine = useRef<HTMLDivElement>(null);
	// Retient pour quel morceau elle s'est ouverte : en choisir un autre sur les pistes montre ses réglages.
	const [ouverteSur, setOuverteSur] = useState<{ choisi: Id | null } | null>(null);
	const lit = ouverteSur !== null && ouverteSur.choisi === choisi;
	const reglages = choisi !== null && !remplace;
	const montre = lit ? 'savoir' : reglages ? 'reglages' : 'liste';
	const savoir = aSavoir({ pistes, deja: choix === 'deja_dedans' ? deja : [], morceaux, retires: vue.retires }, cadre);

	// Ce qui avait le clavier s'en va avec sa vue : la suivante le reprend.
	const avant = useRef(montre);
	useEffect(() => {
		if (avant.current === montre || racine.current === null) return;
		avant.current = montre;
		const volet = racine.current.closest<HTMLElement>('.volet')!;
		volet.scrollTop = 0;
		if (document.activeElement === document.body) racine.current.querySelector<HTMLElement>(PREMIER_BOUTON)?.focus({ preventScroll: true });
		// Fenêtre étroite : le volet est sous les pistes.
		if (montre !== 'liste' && matchMedia('(max-width: 600px)').matches) volet.closest('.inspecteur')!.scrollIntoView({ block: 'start' });
	}, [montre]);

	const partie = trouver(pistes, choisi)?.partie;
	const titre = partie === undefined ? '' : musique.titreDe(partie.morceau);
	/** « + » ou double-clic : sur une piste, ou à la place du morceau qu'on remplace. */
	const prendre = (id: Id) => {
		const [instant, neuf] = [lecteur.instant(), nouvelId()];
		if (choix === 'deja_dedans') musique.choisirMusique('deja_dedans', (notes) => (notes.includes(id) ? notes.filter((un) => un !== id) : [...notes, id]));
		else if (remplace) faire('remplacer', (avant) => remplacer(avant, choisi!, id, cadre));
		else faire('ajouter', (avant) => ajouter(avant, id, instant, cadre, neuf));
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const retire = (evenement.key === 'Delete' || evenement.key === 'Backspace') && reglages;
		if (evenement.key !== 'Escape' && !retire) return;
		if (evenement.target instanceof HTMLInputElement && evenement.target.type !== 'range') return;
		evenement.preventDefault();
		if (retire) supprimer();
		else if (lit) setOuverteSur(null);
		else musique.reculer();
	};
	return (
		<div ref={racine} className="volet-musique" onKeyDown={surTouche}>
			<div key={montre} className="vue-musique">
				{montre === 'savoir' && (
					<>
						<header className="tete-reglages"><BoutonIcone className="retour" icone={ArrowLeft} nom={T.RETOUR} onClick={() => setOuverteSur(null)} /><h3>{T.AVANT_DE_POSER}</h3></header>
						<ul className="alertes">
							{savoir.map(({ cle, texte, partie: concernee }) => (
								<li key={cle}><TriangleAlert className="icone petite" aria-hidden /><span>{fr(texte)} {concernee !== undefined && concernee !== choisi && <button type="button" className="lien" onClick={() => { setOuverteSur(null); musique.choisir(concernee); }}>{T.LE_CHOISIR}</button>}</span></li>
							))}
						</ul>
						{vue.credits.length > 0 && <div className="credits"><p className="discret">{T.CREDITS}</p><p className="texte-libre">{vue.credits.join('\n')}</p><Copier texte={vue.credits.join('\n')} quoi={T.LES_CREDITS} /></div>}
					</>
				)}
				{montre === 'reglages' && (
					<>
						<header className="tete-reglages">
							<BoutonIcone className="retour" icone={ArrowLeft} nom={T.RETOUR_LISTE} onClick={() => musique.choisir(null)} />
							<h3 className="coupe">{fr(titre)}</h3>
							<Bouton icone={Replace} onClick={() => setRemplace(true)}>{T.REMPLACER}</Bouton>
						</header>
						<ReglagesPartie musique={musique} cadre={cadre} instant={lecteur.instant} />
					</>
				)}
				{montre === 'liste' && (
					<>
						{remplace ? <div className="remplacement"><p>{fr(T.choisirRemplacant(titre))}</p><Bouton onClick={() => setRemplace(false)}>{T.ANNULER_REMPLACEMENT}</Bouton></div> : <Choix musique={musique} />}
						{choix === 'dans_le_reseau' && <p className="discret">{fr(T.DANS_LE_RESEAU)}</p>}
						{choix === 'deja_dedans' && <p className="discret">{fr(T.DESIGNER)}</p>}
						<ListeMorceaux lecteur={lecteur} prendre={prendre} nomDePrise={remplace ? (autre) => T.mettreALaPlace(autre, titre) : T.ajouterTitre} sauf={remplace ? partie!.morceau : null} coches={choix === 'deja_dedans' ? deja : null} />
					</>
				)}
			</div>
			<Pied musique={musique} pose={pose} savoir={savoir} voirSavoir={montre === 'liste' ? () => setOuverteSur({ choisi }) : null} bref={reglages} etatMelange={etatMelange} reessayer={reessayer} />
		</div>
	);
}
