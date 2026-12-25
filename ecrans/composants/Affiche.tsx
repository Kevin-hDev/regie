import { Film } from 'lucide-react';
import { useState } from 'react';
import './affiche.css';

/** Sortie de la page, une image continue de se charger : celles qu'on regarde attendraient derrière elle. */
const abandonner = (image: HTMLImageElement) => () => image.removeAttribute('src');

/** L'image d'une vidéo, en 9:16. adresse null : pas de copie dans Régie. Le titre est écrit à côté : l'image n'est pas lue. */
export function Affiche({ adresse, petite = false }: { adresse: string | null; petite?: boolean }) {
	const [cassee, setCassee] = useState<string | null>(null);
	return (
		<span className="affiche" data-petite={petite || undefined}>
			{adresse !== null && adresse !== cassee ? <img ref={abandonner} src={adresse} alt="" loading="lazy" decoding="async" draggable={false} onError={() => setCassee(adresse)} /> : <Film className="icone" aria-hidden />}
		</span>
	);
}
