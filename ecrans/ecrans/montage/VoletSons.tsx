// Les sons de la bibliothèque : on les écoute, puis on les pose au trait de lecture.
import { Check, Pause, Play, Plus, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Capsule } from '../../composants/Capsule.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { useMorceaux } from '../../composants/useMorceaux.ts';
import { Message, Zone } from '../../composants/Zone.tsx';
import { aller, lien } from '../../coquille/route.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { useEcoute } from '../../son/useEcoute.ts';
import { SON_ILLISIBLE, ecouter } from '../../textes/bibliotheque.ts';
import { contient, fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { horloge } from '../../textes/temps.ts';
import { CHEMINS } from '../bibliotheque/rayons.ts';
import type { Prendre } from './Ajouter.tsx';
import { BruitagesLivres, useLivres } from './BruitagesLivres.tsx';
import { Enregistrer } from './Enregistrer.tsx';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { EtatMontage } from './useMontage.ts';

type RayonSon = keyof typeof T.RAYONS_SONS;
const RAYONS = (Object.keys(T.RAYONS_SONS) as RayonSon[]).map((valeur) => ({ valeur, texte: T.RAYONS_SONS[valeur] }));

type Props = { montage: EtatMontage; instant: () => number; prendre: Prendre; lecteur: LecteurMontage };
export function VoletSons({ montage, instant, prendre, lecteur }: Props) {
	const { vu: { montage: ecrit, lecture_seule: fige } } = montage;
	const [rayon, setRayon] = useState<RayonSon>('musique');
	const [mots, setMots] = useState('');
	const [ecoute, setEcoute] = useState<string | null>(null);
	const lus = useLecture({ type: 'bibliotheque' });
	const plateforme = usePlateforme();
	const son = useEcoute();
	const trouves = (lus.donnees ?? []).filter((un) => un.rayon === rayon && (mots === '' || contient(`${un.titre} ${un.auteur}`, mots)));
	const livres = useLivres(mots);
	const { visibles, fin } = useMorceaux(trouves.length, `${rayon} ${mots}`);
	const servis = new Set([...ecrit.pistes.flatMap(({ parties }) => parties.map(({ morceau }) => morceau))]);
	const jouer = (id: string, adresse: string) => {
		if (ecoute === id && son.etat.lecture) return son.arreter();
		setEcoute(id);
		son.jouer(plateforme.media(adresse));
	};
	return (
		<div className="panneau">
			<audio {...son.branchements} />
			<Capsule nom={T.SONS} valeur={rayon} choix={RAYONS} quand={setRayon} pleine />
			<Recherche nom={T.RECHERCHER} valeur={mots} quand={setMots} />
			<div className="defile">
				<Zone etat={lus.etat} vide={trouves.length === 0} reessayer={lus.reessayer} siVide={mots === ''
					? <Message texte={T.AUCUN_SON} action={<Bouton onClick={() => aller(lien(CHEMINS[rayon]))}>{T.RAYONS_SONS[rayon]}</Bouton>} />
					: rayon === 'bruitage' && livres.trouves.length > 0 ? null : <Message texte={T.RIEN_TROUVE} />}>
					<ul className="liste-sons" aria-label={T.LISTE_SONS}>
						{trouves.slice(0, visibles).map((un) => {
							const joue = ecoute === un.id && son.etat.lecture;
							const rate = ecoute === un.id && son.etat.panne;
							return (
								<li key={un.id} className="son-liste" onPointerDown={(evenement) => { if (!fige) prendre(evenement, { nom: un.titre, ajout: { type: 'element', element: un.id }, genre: 'son', sorte: rayon, dureeS: un.mesures?.duree_s ?? 0 }); }}>
									{un.adresse === null || rate
										? <span role="img" aria-label={SON_ILLISIBLE} title={SON_ILLISIBLE}><TriangleAlert className="icone petite" aria-hidden /></span>
										: <BoutonIcone icone={joue ? Pause : Play} nom={ecouter(un.titre)} aria-pressed={joue} onClick={() => jouer(un.id, un.adresse!)} />}
									<p><span className="coupe">{un.titre}</span><span className="discret petit coupe">{fr(un.auteur)}</span></p>
									<span className="discret petit">{un.mesures ? horloge(un.mesures.duree_s) : ''}</span>
									{!fige && <BoutonIcone icone={servis.has(un.id) ? Check : Plus} nom={T.ajouterSon(un.titre)} onClick={() => montage.ajouter([{ type: 'element', element: un.id }], instant())} />}
								</li>
							);
						})}
					</ul>
					<div ref={fin} key={visibles} />
				</Zone>
				{rayon === 'bruitage' && <BruitagesLivres montage={montage} instant={instant} prendre={prendre} mots={mots} ecoute={{ joue: son.etat.lecture ? ecoute : null, rate: son.etat.panne ? ecoute : null, jouer }} />}
			</div>
			<Enregistrer key={ecrit.video} montage={montage} lecteur={lecteur} aS={instant} />
		</div>
	);
}
