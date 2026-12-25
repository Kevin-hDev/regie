// Les volets de la vidéo : les quatre du montage côte à côte, les autres dans un menu à côté. Ouvert, l'un de ceux-là s'écrit dessous.
import { Ellipsis } from 'lucide-react';
import { Capsule } from '../../composants/Capsule.tsx';
import { Menu } from '../../composants/Menu.tsx';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import * as T from '../../textes/video.ts';

export type Onglet = keyof typeof T.ONGLETS;
const COTE_A_COTE = ['musique', 'couverture', 'retours', 'legende'] as const;
const AU_MENU = ['sorties', 'controle', 'paroles', 'script', 'fichiers'] as const;
const A_FAIRE = ['musique', 'couverture', 'legende'] as const;
export const estOnglet = (nom: string | null): nom is Onglet => nom !== null && Object.hasOwn(T.ONGLETS, nom);

/** Le volet où il reste quelque chose à faire à cette étape. */
export const premierOnglet = ({ manque }: VideoVue): Onglet => A_FAIRE.find((nom) => manque.some(({ quoi, maintenant }) => quoi === nom && maintenant)) ?? 'retours';

type Props = { volet: string; onglet: Onglet; choisir: (onglet: Onglet) => void; retours: number };

export function Onglets({ volet, onglet, choisir, retours }: Props) {
	const auMenu = AU_MENU.find((nom) => nom === onglet);
	return (
		<div className="onglets">
			<Capsule pleine nom={T.VOLETS} onglets={volet} valeur={auMenu === undefined ? (onglet as (typeof COTE_A_COTE)[number]) : null} quand={choisir} choix={COTE_A_COTE.map((valeur) => ({ valeur, texte: T.ONGLETS[valeur], compte: valeur === 'retours' ? retours : undefined }))} />
			<Menu nom={auMenu === undefined ? T.AUTRES_VOLETS : T.autreVolet(T.ONGLETS[auMenu])} icone={Ellipsis} actif={auMenu !== undefined} sections={[{ unSeul: true, entrees: AU_MENU.map((nom) => ({ cle: nom, texte: T.ONGLETS[nom], coche: nom === onglet, faire: () => choisir(nom) })) }]} />
			{auMenu !== undefined && <h2>{T.ONGLETS[auMenu]}</h2>}
		</div>
	);
}
