// L'onglet Script : les textes du dossier, celui que l'adresse demande ou le script reconnu ouvert d'office.
import { FilePlus2, FileText } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { Message, Zone } from '../../../composants/Zone.tsx';
import { noterParametres } from '../../../coquille/route.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { NOM_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/scripts.ts';
import { Editeur } from './Editeur.tsx';

function Ouvert({ video, chemin, nom }: { video: string; chemin: string; nom: string }) {
	const { donnees, etat, reessayer } = useLecture({ type: 'lire_texte', video, chemin });
	return <Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}>{donnees && <Editeur video={video} chemin={chemin} nom={nom} lu={donnees} />}</Zone>;
}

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
	const [voulu, setVoulu] = useState(() => textes.find(({ chemin }) => chemin === demande)?.chemin ?? null);
	const ouvrir = (chemin: string) => { setVoulu(chemin); noterParametres({ fichier: null }); };
	const [nouveau, setNouveau] = useState(false);
	// Le texte qu'on vient de créer n'est pas encore dans la liste relue.
	const reconnu = textes.find(({ chemin }) => chemin === detail.fiche.pieces.script?.chemin) ?? textes.find(({ role }) => role === 'script') ?? textes[0];
	const chemin = voulu ?? reconnu?.chemin ?? null;
	const nom = textes.find((texte) => texte.chemin === chemin)?.nom ?? chemin?.split('/').at(-1) ?? '';
	// Une fois ouvert, un texte reste ouvert : un autre fichier qui arrive ne le remplace pas sous les doigts.
	if (voulu === null && reconnu !== undefined) setVoulu(reconnu.chemin);
	return (
		<div className="volet-script">
			<div className="choix-texte">
				{textes.length > 1 && <Menu nom={T.CHOIX_TEXTE} texte={nom} icone={FileText} sections={[{ unSeul: true, entrees: textes.map((texte) => ({ cle: texte.chemin, texte: texte.nom, coche: texte.chemin === chemin, faire: () => ouvrir(texte.chemin) })) }]} />}
				{textes.length === 1 && <p className="coupe">{nom}</p>}
				<Bouton icone={FilePlus2} onClick={() => setNouveau(true)}>{T.NOUVEAU}</Bouton>
			</div>
			{chemin === null ? <Message texte={T.AUCUN} /> : <Ouvert key={chemin} video={video} chemin={chemin} nom={nom} />}
			{nouveau && <Nouveau video={video} fermer={() => setNouveau(false)} ouvrir={ouvrir} />}
		</div>
	);
}
