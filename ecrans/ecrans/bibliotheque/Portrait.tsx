import { ImageOff } from 'lucide-react';
import { useState } from 'react';
import { IMAGE_ILLISIBLE } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';

/** L'image entière. Régie ne mesure pas les images : leur taille se lit une fois le fichier chargé. */
export function Portrait({ adresse, titre, quandLue }: { adresse: string | null; titre: string; quandLue: (largeur: number, hauteur: number) => void }) {
	const [cassee, setCassee] = useState(false);
	return (
		<div className="portrait">
			{adresse === null || cassee
				? <><ImageOff className="icone" aria-hidden /><p className="discret petit">{fr(IMAGE_ILLISIBLE)}</p></>
				: <img src={adresse} alt={fr(titre)} draggable={false} onLoad={({ currentTarget }) => quandLue(currentTarget.naturalWidth, currentTarget.naturalHeight)} onError={() => setCassee(true)} />}
		</div>
	);
}
