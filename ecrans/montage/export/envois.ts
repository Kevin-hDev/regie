// Ce que le fil d'export envoie au moteur.
import { envoyerOctets } from '../../plateforme/octets.ts';

export type Envoi = (place: number, image: number, octets: Uint8Array<ArrayBuffer> | null) => Promise<void>;

/** `place` : dans le fichier. `image` : le nombre d'images déjà codées ; en secours, le rang de celle-ci. Sans octets, un signe de vie. */
export async function envoyer(adresse: string, place: number, image: number, octets: Uint8Array<ArrayBuffer> | null): Promise<void> {
	const statut = await envoyerOctets(`${adresse}?p=${place}&i=${image}`, octets);
	if (statut !== 204) throw new Error(`Le moteur a refusé l'image ${image} (${statut})`);
}
