// Un fichier de texte, lu puis ouvert dans son éditeur.
import type { ComponentProps } from 'react';
import { Zone } from '../../../composants/Zone.tsx';
import { useLecture } from '../../../donnees/useLecture.ts';
import { Editeur } from './Editeur.tsx';

export function TexteOuvert({ video, chemin, nom, pied }: Omit<ComponentProps<typeof Editeur>, 'lu'>) {
	const { donnees, etat, reessayer } = useLecture({ type: 'lire_texte', video, chemin });
	return <Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}>{donnees && <Editeur video={video} chemin={chemin} nom={nom} lu={donnees} pied={pied} />}</Zone>;
}
