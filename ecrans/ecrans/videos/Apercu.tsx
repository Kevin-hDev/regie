// À droite de la liste : la vidéo choisie, ce qui lui manque, et de quoi l'ouvrir.
import { useRef } from 'react';
import { Affiche } from '../../composants/Affiche.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Etat } from '../../composants/Etat.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import { prochaine } from '../../donnees/sorties.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { fr } from '../../textes/francais.ts';
import { duree, jour, moment } from '../../textes/temps.ts';
import { APERCU, DETAILS, FICHIERS, MANQUES, OUVRIR, RETIRER, nomEtape, plusTard } from '../../textes/videos.ts';
import { sectionsEtapes, type useClassement } from './classement.ts';
import { genreFichier, useAffiche } from './LigneVideo.tsx';

type Props = { video: VideoVue; listes: ListeEtapes[]; ouvrir: (id: string) => void } & Pick<ReturnType<typeof useClassement>, 'classer' | 'retirer'>;

export function Apercu({ video, listes, ouvrir, classer, retirer }: Props) {
	const affiche = useAffiche();
	const maintenant = useMaintenant();
	const sortie = prochaine(video);
	const volet = useRef<HTMLElement>(null);
	useRetourDansEcran(volet);
	// L'absence de fichier se dit déjà, avec quoi faire.
	const manques = video.etape.type === 'en_cours' ? video.manque.filter(({ quoi }) => quoi !== 'video' || video.fichier !== 'aucun') : [];
	const gestes = [...sectionsEtapes(listes, (etape) => void classer([video.id], etape), { actuelle: video.etape }), { entrees: [{ cle: 'retirer', texte: RETIRER, faire: () => void retirer([video.id]) }] }];
	const fichier = video.fichier === 'present' ? null : FICHIERS[video.fichier];
	return (
		<aside ref={volet} className="apercu defile detail" aria-label={APERCU}>
			<Affiche adresse={affiche(video)} />
			<h2>{fr(video.titre)}</h2>
			<dl>
				<dt>{DETAILS.etape}</dt><dd><Menu nom={DETAILS.etape} texte={nomEtape(video.etape, listes)} sections={gestes} /></dd>
				{sortie && <><dt>{DETAILS.sortie}</dt><dd>{moment(sortie.le, maintenant)}</dd></>}
				{video.mesures && <><dt>{DETAILS.duree}</dt><dd>{duree(video.mesures.duree_s)}</dd></>}
				<dt>{DETAILS.modifiee}</dt><dd>{jour(video.modifiee_le)}</dd>
				{video.retours_ouverts > 0 && <><dt>{DETAILS.retours}</dt><dd>{video.retours_ouverts}</dd></>}
			</dl>
			{fichier && <div className="pieces"><Etat genre={genreFichier(video.fichier)} texte={fichier.nom} /><p className="discret petit">{fr(fichier.quoiFaire)}</p></div>}
			{manques.length > 0 && <div className="pieces">{manques.map(({ quoi, maintenant }) => <Etat key={quoi} genre={maintenant ? 'manque' : 'neutre'} texte={maintenant ? MANQUES[quoi] : plusTard(MANQUES[quoi])} />)}</div>}
			<Bouton genre="fort" onClick={() => ouvrir(video.id)}>{OUVRIR}</Bouton>
		</aside>
	);
}
