// Le volet Légende : la commune, qui est un fichier, et celles que la personne veut différentes pour un réseau.
import { Logo } from '../../../composants/Logo.tsx';
import { MessageSquareText } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Message } from '../../../composants/Zone.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { RESEAUX } from '../../../textes/francais.ts';
import * as T from '../../../textes/legendes.ts';
import { TexteOuvert } from '../scripts/TexteOuvert.tsx';
import { useTexteOuvert } from '../scripts/useTexteOuvert.ts';
import { LegendeReseau } from './LegendeReseau.tsx';
import { PiedLegende } from './PiedLegende.tsx';
import './legende.css';

const TOUS = Object.keys(RESEAUX) as Reseau[];

export function VoletLegende({ detail }: { detail: VideoDetail }) {
	const { fiche, fichiers, musique: { credits } } = detail;
	const [reseau, setReseau] = useState<Reseau | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const { agir, enCours } = useAction();
	const commune = useTexteOuvert(fiche.id, fichiers.filter(({ genre }) => genre === 'texte'), fichiers.find(({ role }) => role === 'legende'), null);
	const creer = () => {
		setErreur(null);
		agir({ type: 'creer_texte', video: fiche.id, nom: T.NOM_DU_FICHIER, role: 'legende' }).then(({ chemin }) => commune.ouvrir(chemin), (cause: unknown) => setErreur(enErreur(cause).message));
	};
	const nom = (un: Reseau) => (fiche.legendes[un] ? T.propre(RESEAUX[un]) : RESEAUX[un]);
	return (
		<div className="volet-script">
			<div className="choix-texte">
				<Menu nom={T.CHOISIR} texte={reseau === null ? T.COMMUNE : RESEAUX[reseau]} icone={reseau === null ? MessageSquareText : undefined} avant={reseau && <Logo de={reseau} />} sections={[
					{ unSeul: true, entrees: [{ cle: 'commune', texte: T.COMMUNE, coche: reseau === null, faire: () => setReseau(null) }, ...TOUS.map((un) => ({ cle: un, texte: nom(un), avant: <Logo de={un} />, coche: un === reseau, faire: () => setReseau(un) }))] },
				]} />
			</div>
			{reseau !== null && <LegendeReseau key={reseau} fiche={fiche} reseau={reseau} credits={credits} sansCommune={commune.chemin === null} />}
			{reseau === null && (commune.chemin === null
				? <Message texte={erreur ?? T.AUCUNE} action={<Bouton genre="fort" enCours={enCours} onClick={creer}>{T.CREER}</Bouton>} />
				: <TexteOuvert key={commune.tour} video={fiche.id} chemin={commune.chemin} nom={commune.nom} pied={(contenu, taper) => <PiedLegende contenu={contenu} taper={taper} credits={credits} />} />)}
		</div>
	);
}
