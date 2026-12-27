// Le zoom de la fenêtre, le même qu'au clavier.
import { Minus, Plus } from 'lucide-react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { changerZoom, useBornesZoom, useZoom } from '../../coquille/zoom.ts';
import * as T from '../../textes/categoriesReglages.ts';
import { fr } from '../../textes/francais.ts';

export function TailleTexte() {
	const palier = Math.round(useZoom() * 100);
	const [bas, haut] = useBornesZoom();
	return (
		<section aria-label={T.TAILLE_TEXTE}>
			<h2>{T.TAILLE_TEXTE}</h2>
			<p>{fr(T.TAILLE_AIDE)}</p>
			<div className="boutons taille-texte">
				<BoutonIcone icone={Minus} nom={T.PLUS_PETIT} aria-disabled={palier <= bas || undefined} onClick={() => changerZoom(-1)} />
				<output className="chiffres">{T.pourCent(palier)}</output>
				<BoutonIcone icone={Plus} nom={T.PLUS_GRAND} aria-disabled={palier >= haut || undefined} onClick={() => changerZoom(1)} />
				{palier !== 100 && <Bouton onClick={() => changerZoom(0)}>{T.TAILLE_NORMALE}</Bouton>}
			</div>
			{palier === haut && haut < 200 && <p className="discret petit">{fr(T.FENETRE_ETROITE)}</p>}
		</section>
	);
}
