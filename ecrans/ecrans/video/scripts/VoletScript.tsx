// L'onglet Script : les textes du dossier, celui que l'adresse demande ou le script reconnu ouvert d'office.
import { FilePlus2, FileText } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Message } from '../../../composants/Zone.tsx';
import { useAction } from '../../../donnees/useAction.ts';
import { NOM_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/scripts.ts';
import { TexteOuvert } from './TexteOuvert.tsx';
import { useTexteOuvert } from './useTexteOuvert.ts';

function Nouveau({ video, fermer, ouvrir }: { video: string; fermer: () => void; ouvrir: (chemin: string) => void }) {
	const [nom, setNom] = useState(T.NOM_PAR_DEFAUT);
	const [erreur, setErreur] = useState<string | null>(null);
	const { agir, enCours } = useAction();
	const creer = () => {
		if (nom.trim() === '' || enCours) return;
		agir({ type: 'creer_texte', video, nom: nom.trim(), role: 'script' }).then((fichier) => { ouvrir(fichier.chemin); fermer(); }, (cause: unknown) => setErreur(enErreur(cause).message));
	};
	return (
		<Feuille titre={T.NOUVEAU} quandFerme={fermer} actions={<Bouton genre="fort" enCours={enCours} disabled={nom.trim() === ''} onClick={creer}>{T.CREER}</Bouton>}>
			<Champ nom={T.NOM} valeur={nom} quand={setNom} max={NOM_CARACTERES} erreur={erreur} focus auClavier={(evenement) => { if (evenement.key === 'Enter') creer(); }} />
		</Feuille>
	);
}

export function VoletScript({ detail, demande }: { detail: VideoDetail; demande: string | null }) {
	const video = detail.fiche.id;
	const textes = detail.fichiers.filter(({ genre }) => genre === 'texte');
	const [nouveau, setNouveau] = useState(false);
	const reconnu = textes.find(({ chemin }) => chemin === detail.fiche.pieces.script?.chemin) ?? textes.find(({ role }) => role === 'script') ?? textes[0];
	const { chemin, nom, tour, ouvrir } = useTexteOuvert(video, textes, reconnu, demande);
	return (
		<div className="volet-script">
			<div className="choix-texte">
				{textes.some((texte) => texte.chemin !== chemin) ? <Menu nom={T.CHOIX_TEXTE} texte={nom} icone={FileText} sections={[{ unSeul: true, entrees: textes.map((texte) => ({ cle: texte.chemin, texte: texte.nom, coche: texte.chemin === chemin, faire: () => ouvrir(texte.chemin) })) }]} /> : textes.length > 0 && <p className="coupe">{nom}</p>}
				<Bouton icone={FilePlus2} onClick={() => setNouveau(true)}>{T.NOUVEAU}</Bouton>
			</div>
			{chemin === null ? <Message texte={T.AUCUN} /> : <TexteOuvert key={tour} video={video} chemin={chemin} nom={nom} />}
			{nouveau && <Nouveau video={video} fermer={() => setNouveau(false)} ouvrir={ouvrir} />}
		</div>
	);
}
