// À droite de la liste : la vidéo regardée, ce qui lui manque, et de quoi l'ouvrir. À trier, elle se classe d'ici.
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
import { RETIRER_DE_MONTAGES } from '../../textes/montage.ts';
import { duree, jour, moment } from '../../textes/temps.ts';
import { APERCU, CLASSER_CELLE_CI, DETAILS, FICHIERS, MANQUES, OUVRIR, nomEtape, plusTard } from '../../textes/videos.ts';
import { Classer, type Classement } from './Classer.tsx';
import { sectionRetraits, sectionsEtapes } from './classement.ts';
import { genreFichier, useAffiche } from './LigneVideo.tsx';

type Props = { video: VideoVue; listes: ListeEtapes[]; ouvrir: (id: string) => void; texte?: string; classement: Classement; sortir: boolean };

export function Apercu({ video, listes, ouvrir, texte = OUVRIR, classement, sortir }: Props) {
	const aTrier = video.etape.type === 'a_trier';
	const affiche = useAffiche();
	const maintenant = useMaintenant();
	const sortie = prochaine(video);
	const volet = useRef<HTMLElement>(null);
	useRetourDansEcran(volet);
	// L'absence de fichier se dit déjà, avec quoi faire.
	const manques = video.etape.type === 'en_cours' ? video.manque.filter(({ quoi }) => quoi !== 'video' || video.fichier !== 'aucun') : [];
	const gestes = [...sectionsEtapes(listes, (etape) => void classement.classer([video.id], etape), { actuelle: video.etape }), sectionRetraits([video], classement)];
	const fichier = video.fichier === 'present' ? null : FICHIERS[video.fichier];
	return (
		<aside ref={volet} className="apercu defile detail" aria-label={APERCU}>
			<Affiche adresse={affiche(video)} />
			<h2>{fr(video.titre)}</h2>
			<dl>
				{aTrier ? video.dossier !== '' && <><dt>{DETAILS.dossier}</dt><dd className="chemin">{video.dossier}</dd></> : <><dt>{DETAILS.etape}</dt><dd><Menu nom={DETAILS.etape} texte={nomEtape(video.etape, listes)} sections={gestes} /></dd></>}
				{sortie && <><dt>{DETAILS.sortie}</dt><dd>{moment(sortie.le, maintenant)}</dd></>}
				{video.mesures && <><dt>{DETAILS.duree}</dt><dd>{duree(video.mesures.duree_s)}</dd></>}
				<dt>{DETAILS.modifiee}</dt><dd>{jour(video.modifiee_le)}</dd>
				{video.retours_ouverts > 0 && <><dt>{DETAILS.retours}</dt><dd>{video.retours_ouverts}</dd></>}
			</dl>
			{fichier && <div className="pieces"><Etat genre={genreFichier(video.fichier)} texte={fichier.nom} /><p className="discret petit">{fr(fichier.quoiFaire)}</p></div>}
			{manques.length > 0 && <div className="pieces">{manques.map(({ quoi, maintenant }) => <Etat key={quoi} genre={maintenant ? 'manque' : 'neutre'} texte={maintenant ? MANQUES[quoi] : plusTard(MANQUES[quoi])} />)}</div>}
			{aTrier && <div className="pieces"><p className="discret">{CLASSER_CELLE_CI}</p><Classer key={video.id} nom={CLASSER_CELLE_CI} ids={[video.id]} listes={listes} classement={classement} /></div>}
			<Bouton genre="fort" onClick={() => ouvrir(video.id)}>{texte}</Bouton>
			{sortir && <Bouton onClick={() => void classement.sortir([video.id])}>{RETIRER_DE_MONTAGES}</Bouton>}
		</aside>
	);
}
