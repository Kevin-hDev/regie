import { Groupe } from '../../../composants/Groupe.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { OMBRE_TEXTE_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { LueurTexte } from '../../../plateforme/contrat/LueurTexte.ts';
import type { OmbreTexte } from '../../../plateforme/contrat/OmbreTexte.ts';
import * as E from '../../../textes/effetsTexte.ts';
import { Couleur } from './Couleur.tsx';
import { EnPart } from './EnPart.tsx';
import type { PourUnStyle } from './reglerDessus.ts';

const OMBRE_DE_DEPART: OmbreTexte = { couleur: '#000000', opacite: 0.6, flou: 0.15, x: 0, y: 0.04 };
const LUEUR_DE_DEPART: LueurTexte = { couleur: '#c2185b', force: 1 };

export function OmbreEtLueur({ style: { ombre, lueur }, essayer, poser }: PourUnStyle) {
	return (
		<Groupe nom={E.OMBRE_ET_LUEUR} memoire="montage-ombre-lueur">
			<Interrupteur nom={E.OMBRE} valeur={Boolean(ombre)} quand={(mise) => poser({ ombre: mise ? OMBRE_DE_DEPART : null })} />
			{ombre && (
				<>
					<Couleur nom={E.COULEUR_OMBRE} valeur={ombre.couleur} quand={(couleur) => poser({ ombre: { ...ombre, couleur } })} />
					<EnPart nom={E.FORCE_OMBRE} valeur={ombre.opacite} max={1} quand={(opacite) => essayer({ ombre: { ...ombre, opacite } })} />
					<EnPart nom={E.FLOU_OMBRE} valeur={ombre.flou} max={OMBRE_TEXTE_MAX} quand={(flou) => essayer({ ombre: { ...ombre, flou } })} />
					<EnPart nom={E.OMBRE_X} valeur={ombre.x} min={-OMBRE_TEXTE_MAX} max={OMBRE_TEXTE_MAX} quand={(x) => essayer({ ombre: { ...ombre, x } })} />
					<EnPart nom={E.OMBRE_Y} valeur={ombre.y} min={-OMBRE_TEXTE_MAX} max={OMBRE_TEXTE_MAX} quand={(y) => essayer({ ombre: { ...ombre, y } })} />
				</>
			)}
			<Interrupteur nom={E.LUEUR} valeur={Boolean(lueur)} quand={(mise) => poser({ lueur: mise ? LUEUR_DE_DEPART : null })} />
			{lueur && (
				<>
					<Couleur nom={E.COULEUR_LUEUR} valeur={lueur.couleur} quand={(couleur) => poser({ lueur: { ...lueur, couleur } })} />
					<EnPart nom={E.FORCE_LUEUR} valeur={lueur.force} max={1} quand={(force) => essayer({ lueur: { ...lueur, force } })} />
				</>
			)}
		</Groupe>
	);
}
