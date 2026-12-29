// Les bruitages fournis par Régie : un clic écoute, le bouton pose au trait de lecture.
import { Check, Pause, Play, Plus, TriangleAlert } from 'lucide-react';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { AjoutMontage } from '../../plateforme/contrat/AjoutMontage.ts';
import { SON_ILLISIBLE, ecouter } from '../../textes/bibliotheque.ts';
import { contient, fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { FOURNIS } from '../../textes/bruitages.ts';
import { horloge } from '../../textes/temps.ts';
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
	// Dans l'ordre du moteur, qui les rend rangés par famille.
	const familles = new Map<string, typeof trouves>();
	for (const son of trouves) familles.set(son.famille, [...(familles.get(son.famille) ?? []), son]);
	return (
		<Zone etat={lus.etat} vide={trouves.length === 0} reessayer={lus.reessayer} siVide={null}>
			<section aria-label={FOURNIS}>
				<h3 className="petit">{fr(FOURNIS)}</h3>
				{[...familles].map(([famille, sons]) => (
					<div key={famille}>
						<h4 className="petit discret">{famille}</h4>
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
										<span className="discret petit">{horloge(duree_s)}</span>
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
