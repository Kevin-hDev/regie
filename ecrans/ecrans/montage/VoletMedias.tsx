// Les fichiers du montage : ceux qui servent portent une coche.
import { AudioLines, Check, LoaderCircle, Plus, TriangleAlert } from 'lucide-react';
import { useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { MenuContextuel, pointDe, type Point } from '../../composants/MenuContextuel.tsx';
import { Progres } from '../../composants/Progres.tsx';
import { useMorceaux } from '../../composants/useMorceaux.ts';
import { Bandeau, Message } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../plateforme/contrat/MediaMontage.ts';
import { commandeTenue } from '../../plateforme/surMac.ts';
import { contient, fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { AU_TRAIT, poserAuTrait } from '../../textes/pistesMontage.ts';
import { ENTREE, avecCommande } from '../../textes/raccourcis.ts';
import { POSER_DESSUS } from '../../textes/montageDessus.ts';
import { horloge } from '../../textes/temps.ts';
import { poserDessus } from './dessus/poserDessus.ts';
import { introuvable } from './introuvable.ts';
import { Vignette } from './Vignette.tsx';
import { VoletVide } from './MontageVide.tsx';
import type { Prendre } from './Ajouter.tsx';
import { ajoutDe, type Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';

export function VoletMedias({ montage, apport, prendre, instant }: { montage: EtatMontage; apport: Apport; prendre: Prendre; instant: () => number }) {
	const { vu: { montage: ecrit, medias, lecture_seule: fige }, preparation, enAjout } = montage;
	const [mots, setMots] = useState('');
	const [choisi, choisir] = useState<Id | null>(null);
	const [menu, setMenu] = useState<{ point: Point; media: MediaMontage } | null>(null);
	const trouves = ecrit.medias.filter(({ nom }) => mots === '' || contient(nom, mots));
	const { visibles, fin } = useMorceaux(trouves.length, mots);
	const servis = new Set([...ecrit.plans.map(({ media }) => media), ...ecrit.pistes.flatMap(({ parties }) => parties.map(({ morceau }) => morceau)), ...ecrit.dessus.flatMap(({ contenu }) => (contenu.sorte === 'media' ? [contenu.media] : []))]);
	const part = preparation.etat?.type === 'en_cours' ? preparation.etat.part : 0;

	const surMenu = (evenement: MouseEvent, media: MediaMontage) => {
		evenement.preventDefault();
		choisir(media.id);
		if (!fige) setMenu({ point: pointDe(evenement), media });
	};
	const surTouche = (evenement: KeyboardEvent, media: MediaMontage) => {
		if (evenement.key !== 'Enter' || !commandeTenue(evenement) || fige || introuvable(medias[media.id])) return;
		evenement.preventDefault();
		if (!evenement.repeat) apport.poserAuTrait(media);
	};
	const deLaBibliotheque = ecrit.medias.some(({ genre, origine }) => genre === 'son' && origine.type === 'bibliotheque');
	const rangees = useLecture({ type: 'bibliotheque' }, { actif: deLaBibliotheque }).donnees;
	const tirer = (evenement: PointerEvent, media: MediaMontage) => {
		if (fige || introuvable(medias[media.id])) return;
		const commun = { nom: media.nom, ajout: ajoutDe(media) };
		// Un fichier son de l'utilisateur est pris pour de la musique, ici comme dans le moteur.
		const sorte = rangees?.find(({ id }) => id === media.id)?.rayon ?? 'musique';
		prendre(evenement, media.genre === 'son' ? { ...commun, genre: 'son', sorte, dureeS: media.mesures.duree_s } : { ...commun, genre: 'plan' });
	};
	const entrees = (media: MediaMontage) => {
		const manque = introuvable(medias[media.id]);
		return [
			...(manque ? [] : [{ cle: 'ajouter', texte: T.AJOUTER_AU_MONTAGE, faire: () => apport.poser(media) }]),
			...(manque || media.genre === 'son' ? [] : [{ cle: 'au_trait', texte: AU_TRAIT, faire: () => apport.poserAuTrait(media) }]),
			...(manque && media.origine.type === 'fichier' ? [{ cle: 'retrouver', texte: T.RETROUVER, faire: () => void apport.choisir(media.id) }] : []),
			...(manque || media.genre === 'son' ? [] : [{ cle: 'dessus', texte: POSER_DESSUS, faire: () => poserDessus(montage, media, instant()) }]),
			{ cle: 'retirer', texte: T.RETIRER_DU_MONTAGE, faire: () => montage.faire('retirer', [{ quoi: 'retirer_media', id: media.id }]) },
		];
	};

	if (ecrit.medias.length === 0) {
		return enAjout ? <Message icone={LoaderCircle} tourne texte={T.AJOUT} /> : <VoletVide apport={apport} fige={fige} />;
	}
	return (
		<div className="panneau">
			<div className="tete-volet">
				<Recherche nom={T.RECHERCHER} valeur={mots} quand={setMots} />
				{!fige && <BoutonIcone icone={Plus} nom={T.AJOUTER_FICHIERS} onClick={() => void apport.choisir()} />}
			</div>
			{enAjout && <Bandeau icone={LoaderCircle} texte={T.AJOUT} />}
			{preparation.erreur !== null
				? <Bandeau texte={preparation.erreur} action={<Bouton onClick={preparation.relancer}>{T.RELANCER}</Bouton>} />
				: montage.vu.a_preparer > 0 && <><Bandeau icone={LoaderCircle} texte={T.PREPARE} /><Progres nom={T.PREPARATION} part={part} /></>}
			<div className="defile">
				{trouves.length === 0 && <p className="discret">{fr(T.RIEN_TROUVE)}</p>}
				<ul className="grille-medias" aria-label={T.LISTE_MEDIAS}>
					{trouves.slice(0, visibles).map((media) => (
						<li key={media.id} onKeyDown={(evenement) => surTouche(evenement, media)}>
							<button type="button" className="media" aria-pressed={choisi === media.id} onClick={() => choisir(media.id)} onContextMenu={(evenement) => surMenu(evenement, media)} onPointerDown={(evenement) => tirer(evenement, media)}
								onDoubleClick={() => { if (!fige && !introuvable(medias[media.id])) apport.poser(media); }}>
								<span className="image">
									<Vignette media={media} vu={medias[media.id]} />
									{media.genre === 'son' && <AudioLines className="icone" aria-hidden />}
									{introuvable(medias[media.id]) && <span className="manque"><TriangleAlert className="icone petite" aria-hidden />{fr(T.INTROUVABLE)}</span>}
									{media.genre !== 'image' && <span className="duree">{horloge(media.mesures.duree_s)}</span>}
									{servis.has(media.id) && <span className="coche" role="img" aria-label={T.DANS_LE_MONTAGE}><Check className="icone" aria-hidden /></span>}
								</span>
								<span className="coupe">{media.nom}</span>
							</button>
							{!fige && !introuvable(medias[media.id]) && <BoutonIcone className="poser" icone={Plus} nom={poserAuTrait(media.nom)} touche={avecCommande(ENTREE)} onClick={() => apport.poserAuTrait(media)} />}
						</li>
					))}
				</ul>
				<div ref={fin} key={visibles} />
			</div>
			{menu && <MenuContextuel nom={menu.media.nom} point={menu.point} fermer={() => setMenu(null)} sections={[{ titre: menu.media.nom, entrees: entrees(menu.media) }]} />}
		</div>
	);
}
