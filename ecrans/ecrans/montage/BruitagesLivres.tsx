// Les bruitages fournis par Régie : un clic écoute, le bouton pose au trait de lecture.
import { Check, Pause, Play, Plus, TriangleAlert } from 'lucide-react';
import { useRef, useState } from 'react';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { AjoutMontage } from '../../plateforme/contrat/AjoutMontage.ts';
import { SON_ILLISIBLE, ecouter } from '../../textes/bibliotheque.ts';
import { contient, fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { AUCUN_ICI, CATEGORIE, FOURNIS, TOUTES_CATEGORIES, categorie } from '../../textes/bruitages.ts';
import { duree } from '../../textes/temps.ts';
import type { Prendre } from './Ajouter.tsx';
import type { EtatMontage } from './useMontage.ts';

/** Les bruitages fournis qui répondent à la recherche : la liste, et ce que dit le volet quand elle est seule à en avoir. */
export function useLivres(mots: string) {
	const lus = useLecture({ type: 'lire_bruitages_livres' });
	return { lus, trouves: (lus.donnees ?? []).filter(({ nom, famille }) => mots === '' || contient(`${nom} ${famille}`, mots)) };
}

type Props = { montage: EtatMontage; instant: () => number; prendre: Prendre; mots: string; ecoute: { joue: string | null; rate: string | null; jouer: (id: string, adresse: string) => void } };
export function BruitagesLivres({ montage, instant, prendre, mots, ecoute }: Props) {
	const { vu: { montage: ecrit, lecture_seule: fige } } = montage;
	const { lus, trouves } = useLivres(mots);
	const bibliotheque = useLecture({ type: 'bibliotheque' }).donnees;
	// Posé une fois, un bruitage fourni est un son de la bibliothèque qui porte son nom.
	const servis = new Set(ecrit.pistes.flatMap(({ parties }) => parties.map(({ morceau }) => morceau)));
	const dedans = new Set((bibliotheque ?? []).filter(({ id, rayon }) => rayon === 'bruitage' && servis.has(id)).map(({ titre }) => titre));
	const [choisie, setChoisie] = useState('');
	const debut = useRef<HTMLElement>(null);
	const choisir = (famille: string) => {
		setChoisie(famille);
		debut.current?.scrollIntoView({ block: 'start' });
	};
	const comptes = new Map<string, number>();
	for (const { famille } of lus.donnees ?? []) comptes.set(famille, (comptes.get(famille) ?? 0) + 1);
	const choix = [['', TOUTES_CATEGORIES], ...[...comptes].map(([famille, nombre]) => [famille, categorie(famille, nombre)])];
	const montres = choisie === '' ? trouves : trouves.filter(({ famille }) => famille === choisie);
	// Dans l'ordre du moteur, qui les rend rangés par famille.
	const familles = new Map<string, typeof trouves>();
	for (const son of montres) familles.set(son.famille, [...(familles.get(son.famille) ?? []), son]);
	return (
		<Zone etat={lus.etat} vide={trouves.length === 0} reessayer={lus.reessayer} siVide={null}>
			<section aria-label={FOURNIS} ref={debut}>
				<header className="tete-fournis">
					<h3 className="petit">{fr(FOURNIS)}</h3>
					<Menu nom={CATEGORIE} texte={choix.find(([famille]) => famille === choisie)?.[1] ?? TOUTES_CATEGORIES} sections={[{ unSeul: true, entrees: choix.map(([famille, texte]) => ({ cle: famille, texte, coche: famille === choisie, faire: () => choisir(famille) })) }]} />
				</header>
				{montres.length === 0 && <p className="discret petit" role="status">{fr(AUCUN_ICI)}</p>}
				{[...familles].map(([famille, sons]) => (
					<div key={famille}>
						<h4 className="petit discret">{famille} ({sons.length})</h4>
						<ul className="liste-sons" aria-label={famille}>
							{sons.map(({ cle, nom, duree_s, adresse }) => {
								const joue = ecoute.joue === cle;
								const ajout: AjoutMontage = { type: 'livre', cle };
								return (
									<li key={cle} className="son-liste" onPointerDown={(evenement) => { if (!fige) prendre(evenement, { nom, ajout, genre: 'son', sorte: 'bruitage', dureeS: duree_s }); }}>
										{ecoute.rate === cle
											? <span role="img" aria-label={SON_ILLISIBLE} title={SON_ILLISIBLE}><TriangleAlert className="icone petite" aria-hidden /></span>
											: <BoutonIcone icone={joue ? Pause : Play} nom={ecouter(nom)} aria-pressed={joue} onClick={() => ecoute.jouer(cle, adresse)} />}
										<p><span className="coupe">{nom}</span></p>
										<span className="discret petit">{duree(duree_s, { dixieme: duree_s < 10 })}</span>
										{!fige && <BoutonIcone icone={dedans.has(nom) ? Check : Plus} nom={T.ajouterSon(nom)} onClick={() => montage.ajouter([ajout], instant())} />}
									</li>
								);
							})}
						</ul>
					</div>
				))}
			</section>
		</Zone>
	);
}
