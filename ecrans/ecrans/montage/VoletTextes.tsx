// Six styles de départ, chacun écrit dans son propre style. Un clic pose le texte au trait de lecture, choisi, sa saisie prête.
import type { CSSProperties } from 'react';
import { useEffect } from 'react';
import { chargerPolice } from '../../montage/chargerPolices.ts';
import type { StyleTexte } from '../../plateforme/contrat/StyleTexte.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montageDessus.ts';
import { neuf } from './dessus/reglerDessus.ts';
import { aEcrire } from './dessus/SaisieDuTexte.tsx';
import { STYLES_DE_TEXTE } from './stylesDeTexte.ts';
import type { EtatMontage } from './useMontage.ts';
import './voletTextes.css';

const apercu = ({ police, gras, couleur, contour, fond }: StyleTexte): CSSProperties => ({
	fontFamily: `"${police}", "Inter Regie"`, fontWeight: gras ? 750 : 500, color: couleur,
	// Une ombre nette plutôt qu'un trait épais : à cette taille, le trait mange la lettre.
	...(contour && { textShadow: ['-1.5px 0', '1.5px 0', '0 -1.5px', '0 1.5px'].map((pas) => `${pas} 0 ${contour.couleur}`).join(', ') }),
	...(fond && { background: fond.couleur, padding: '3px 11px', borderRadius: 6 }),
});

export function VoletTextes({ montage, instant }: { montage: EtatMontage; instant: () => number }) {
	const { lecture_seule: fige, montage: { format } } = montage.vu;
	// Sans la police, l'aperçu montrerait un autre dessin que la vidéo.
	useEffect(() => { for (const { style } of STYLES_DE_TEXTE) void chargerPolice(style.police); }, []);
	const poser = (style: StyleTexte) => {
		const dessus = neuf({ sorte: 'texte', texte: fr(T.TEXTE), style }, instant(), format.images_par_s);
		montage.faire('texte', [{ quoi: 'poser_dessus', dessus, rang: null }]);
		montage.choisir(dessus.id);
		aEcrire();
	};
	return (
		<div className="panneau">
			<div className="defile">
				<ul className="grille-styles">
					{STYLES_DE_TEXTE.map(({ cle, nom, style }) => (
						<li key={cle}>
							<button type="button" className="style-texte" disabled={fige} onClick={() => poser(style)}>
								<span className="image" aria-hidden><span style={apercu(style)}>{fr(T.EXEMPLE)}</span></span>
								<span className="petit discret coupe" aria-hidden>{fr(nom)}</span>
								<span className="lu-seulement">{fr(T.posCe(fr(nom)))}</span>
							</button>
						</li>
					))}
				</ul>
			</div>
		</div>
	);
}
