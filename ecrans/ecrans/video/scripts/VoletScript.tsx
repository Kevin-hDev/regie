// L'onglet Script : les textes du dossier, celui que l'adresse demande ou le script reconnu ouvert d'office.
import { FilePlus2, FileText } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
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
import { emporter } from './useEnregistreur.ts';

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
	/** Change avec le texte choisi, pas avec le nom de son fichier : l'éditeur garde alors le clavier. */
	const [tour, setTour] = useState(0);
	const ouvrir = (chemin: string) => { setVoulu(chemin); setTour((avant) => avant + 1); noterParametres({ fichier: null }); };
	const [nouveau, setNouveau] = useState(false);
	const reconnu = textes.find(({ chemin }) => chemin === detail.fiche.pieces.script?.chemin) ?? textes.find(({ role }) => role === 'script') ?? textes[0];
	const chemin = voulu ?? reconnu?.chemin ?? null;
	const ouvert = textes.find((texte) => texte.chemin === chemin);
	const nom = ouvert?.nom ?? chemin?.split('/').at(-1) ?? '';
	// Une fois ouvert, un texte reste ouvert : un autre fichier qui arrive ne le remplace pas sous les doigts.
	if (voulu === null && reconnu !== undefined) setVoulu(reconnu.chemin);
	const vu = useRef(ouvert);
	useEffect(() => {
		if (ouvert !== undefined) { vu.current = ouvert; return; }
		const avant = vu.current;
		// Jamais vu dans la liste : on vient de le créer, elle n'est pas encore relue.
		if (avant === undefined || avant.chemin !== chemin) return;
		// Renommé, un fichier garde sa taille et sa date. Retiré du dossier, il laisse la place au texte reconnu.
		const suivant = textes.find(({ octets, modifie_le }) => octets === avant.octets && modifie_le === avant.modifie_le) ?? reconnu;
		if (suivant === undefined) return;
		const passage = emporter(video, avant.chemin, suivant.chemin);
		if (passage === 'suit') setVoulu(suivant.chemin);
		if (passage === 'change') ouvrir(suivant.chemin);
	});
	return (
		<div className="volet-script">
			<div className="choix-texte">
				{textes.some((texte) => texte.chemin !== chemin) ? <Menu nom={T.CHOIX_TEXTE} texte={nom} icone={FileText} sections={[{ unSeul: true, entrees: textes.map((texte) => ({ cle: texte.chemin, texte: texte.nom, coche: texte.chemin === chemin, faire: () => ouvrir(texte.chemin) })) }]} /> : textes.length > 0 && <p className="coupe">{nom}</p>}
				<Bouton icone={FilePlus2} onClick={() => setNouveau(true)}>{T.NOUVEAU}</Bouton>
			</div>
			{chemin === null ? <Message texte={T.AUCUN} /> : <Ouvert key={tour} video={video} chemin={chemin} nom={nom} />}
			{nouveau && <Nouveau video={video} fermer={() => setNouveau(false)} ouvrir={ouvrir} />}
		</div>
	);
}
