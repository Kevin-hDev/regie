// La saisie d'un retour. Entrée enregistre, Maj+Entrée va à la ligne, Échap ferme en gardant le texte.
import { useEffect, useRef, type KeyboardEvent } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { RETOUR_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import { FERMER } from '../../../textes/composants.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/retours.ts';
import { horloge } from '../../../textes/temps.ts';
import type { Retours } from './useRetours.ts';

export function Saisie({ retours, image }: { retours: Retours; /** Faux : rien à toucher (son, ou fichier illisible). */ image: boolean }) {
	const cadre = useRef<HTMLDivElement>(null);
	const { brouillon, erreur, enCours } = retours;
	const saisie = () => cadre.current?.querySelector('textarea');
	// Le clavier arrive dans le texte, au bout de ce qui est déjà écrit.
	useEffect(() => { const zone = saisie(); zone?.focus(); zone?.setSelectionRange(zone.value.length, zone.value.length); }, [brouillon?.id, brouillon?.instantS]);
	if (!brouillon) return null;
	const instant = horloge(brouillon.instantS, { dixieme: true });
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key === 'Escape') { evenement.preventDefault(); evenement.stopPropagation(); retours.fermer(); }
		if (evenement.key !== 'Enter' || evenement.shiftKey || evenement.nativeEvent.isComposing) return;
		evenement.preventDefault();
		retours.enregistrer();
	};
	const montrer = () => {
		retours.changer({ ...brouillon, point: brouillon.point ?? { x: 0.5, y: 0.5 } });
		requestAnimationFrame(() => document.querySelector<HTMLElement>('.point-image.saisi')?.focus());
	};
	return (
		<div ref={cadre} className="saisie-retour">
			<h3>{fr(brouillon.id === null ? T.nouveauRetour(instant) : T.correction(instant))}</h3>
			<Champ nom={T.A_CHANGER} valeur={brouillon.texte} quand={(texte) => retours.changer({ ...brouillon, texte })} lignes={4} max={RETOUR_CARACTERES} auClavier={surTouche} erreur={erreur} aide={T.AIDE_SAISIE} fige={enCours} />
			{image && brouillon.id === null && (
				<p className="discret petit">
					{fr(brouillon.point ? T.ENDROIT_MONTRE : T.TOUCHER)}{' '}
					<Bouton genre="lien" onClick={montrer}>{T.MONTRER_ENDROIT}</Bouton>
					{brouillon.point && <Bouton genre="lien" onClick={() => retours.changer({ ...brouillon, point: null })}>{T.ENLEVER}</Bouton>}
				</p>
			)}
			<div className="boutons">
				<Bouton genre="fort" enCours={enCours} disabled={brouillon.texte.trim() === ''} onClick={retours.enregistrer}>{T.ENREGISTRER}</Bouton>
				<Bouton onClick={retours.fermer}>{FERMER}</Bouton>
				<Bouton onClick={retours.jeter}>{T.JETER}</Bouton>
			</div>
		</div>
	);
}
