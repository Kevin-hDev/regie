// Les fichiers du montage : ceux qui servent portent une coche.
import { AudioLines, Check, LoaderCircle, Plus, TriangleAlert } from 'lucide-react';
import { useState, type MouseEvent } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Recherche } from '../../composants/Champ.tsx';
import { MenuContextuel, pointDe, type Point } from '../../composants/MenuContextuel.tsx';
import { Progres } from '../../composants/Progres.tsx';
import { useMorceaux } from '../../composants/useMorceaux.ts';
import { Bandeau, Message } from '../../composants/Zone.tsx';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { MediaMontage } from '../../plateforme/contrat/MediaMontage.ts';
import { contient, fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { horloge } from '../../textes/temps.ts';
import { Vignette } from './Vignette.tsx';
import { VoletVide } from './MontageVide.tsx';
import type { Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';

const MANQUE = ['introuvable', 'source_absente', 'aucun'];

export function VoletMedias({ montage, apport }: { montage: EtatMontage; apport: Apport }) {
	const { vu: { montage: ecrit, medias, lecture_seule: fige }, preparation, enAjout } = montage;
	const [mots, setMots] = useState('');
	const [choisi, choisir] = useState<Id | null>(null);
	const [menu, setMenu] = useState<{ point: Point; media: MediaMontage } | null>(null);
	const trouves = ecrit.medias.filter(({ nom }) => mots === '' || contient(nom, mots));
	const { visibles, fin } = useMorceaux(trouves.length, mots);
	const servis = new Set([...ecrit.plans.map(({ media }) => media), ...ecrit.pistes.flatMap(({ parties }) => parties.map(({ morceau }) => morceau))]);
	const part = preparation.etat?.type === 'en_cours' ? preparation.etat.part : 0;

	const surMenu = (evenement: MouseEvent, media: MediaMontage) => {
		evenement.preventDefault();
		choisir(media.id);
		if (!fige) setMenu({ point: pointDe(evenement), media });
	};
	const entrees = (media: MediaMontage) => {
		const manque = MANQUE.includes(medias[media.id]?.fichier ?? '');
		return [
			...(manque ? [] : [{ cle: 'ajouter', texte: T.AJOUTER_AU_MONTAGE, faire: () => apport.poser(media) }]),
			...(manque && media.origine.type === 'fichier' ? [{ cle: 'retrouver', texte: T.RETROUVER, faire: () => void apport.choisir(media.id) }] : []),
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
						<li key={media.id}>
							<button type="button" className="media" aria-pressed={choisi === media.id} onClick={() => choisir(media.id)} onContextMenu={(evenement) => surMenu(evenement, media)}
								onDoubleClick={() => { if (!fige && !MANQUE.includes(medias[media.id]?.fichier ?? '')) apport.poser(media); }}>
								<span className="image">
									<Vignette media={media} vu={medias[media.id]} />
									{media.genre === 'son' && <AudioLines className="icone" aria-hidden />}
									{MANQUE.includes(medias[media.id]?.fichier ?? '') && <span className="manque"><TriangleAlert className="icone petite" aria-hidden />{fr(T.INTROUVABLE)}</span>}
									{media.genre !== 'image' && <span className="duree">{horloge(media.mesures.duree_s)}</span>}
									{servis.has(media.id) && <span className="coche" role="img" aria-label={T.DANS_LE_MONTAGE}><Check className="icone" aria-hidden /></span>}
								</span>
								<span className="coupe">{media.nom}</span>
							</button>
						</li>
					))}
				</ul>
				<div ref={fin} key={visibles} />
			</div>
			{menu && <MenuContextuel nom={menu.media.nom} point={menu.point} fermer={() => setMenu(null)} sections={[{ titre: menu.media.nom, entrees: entrees(menu.media) }]} />}
		</div>
	);
}
