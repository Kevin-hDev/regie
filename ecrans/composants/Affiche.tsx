import { Film } from 'lucide-react';
import { useState } from 'react';
import './affiche.css';

/** L'image d'une vidéo, en 9:16. adresse null : pas de copie dans Régie. Le titre est écrit à côté : l'image n'est pas lue. */
export function Affiche({ adresse, petite = false }: { adresse: string | null; petite?: boolean }) {
	const [cassee, setCassee] = useState<string | null>(null);
	return (
		<span className="affiche" data-petite={petite || undefined}>
			{adresse !== null && adresse !== cassee ? <img src={adresse} alt="" loading="lazy" decoding="async" draggable={false} onError={() => setCassee(adresse)} /> : <Film className="icone" aria-hidden />}
		</span>
	);
}
