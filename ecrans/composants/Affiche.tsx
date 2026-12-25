import { Film, type LucideIcon } from 'lucide-react';
import { useState } from 'react';
import './affiche.css';

/** Sortie de la page, une image continue de se charger : celles qu'on regarde attendraient derrière elle. */
const abandonner = (image: HTMLImageElement) => () => image.removeAttribute('src');

/** L'image d'une vidéo ou d'un élément, en 9:16. adresse null : pas de copie dans Régie, `icone` tient sa place. Le titre est écrit à côté : l'image n'est pas lue. */
export function Affiche({ adresse, petite = false, icone: Icone = Film }: { adresse: string | null; petite?: boolean; icone?: LucideIcon }) {
	const [cassee, setCassee] = useState<string | null>(null);
	return (
		<span className="affiche" data-petite={petite || undefined}>
			{adresse !== null && adresse !== cassee ? <img ref={abandonner} src={adresse} alt="" loading="lazy" decoding="async" draggable={false} onError={() => setCassee(adresse)} /> : <Icone className="icone" aria-hidden />}
		</span>
	);
}
