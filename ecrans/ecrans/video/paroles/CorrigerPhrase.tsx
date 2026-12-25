// La saisie d'une phrase, à sa place dans la liste. Entrée enregistre, Échap abandonne.
import { useEffect, useRef, type KeyboardEvent } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { PHRASE_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import type { Phrase } from '../../../plateforme/contrat/Phrase.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/paroles.ts';
import { texteDe } from './motDit.ts';
import type { Correction } from './useCorrection.ts';

type Props = { phrase: Phrase; correction: Correction; enregistrer: () => void; abandonner: () => void };

export function CorrigerPhrase({ phrase, correction: { brouillon, erreur, enCours, aSaisir, ecrire }, enregistrer, abandonner }: Props) {
	const cadre = useRef<HTMLDivElement>(null);
	useEffect(() => {
		if (!aSaisir.current) return;
		aSaisir.current = false;
		const saisie = cadre.current!.querySelector('textarea')!;
		saisie.focus();
		saisie.setSelectionRange(saisie.value.length, saisie.value.length);
	});
	if (brouillon === null) return null;
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.nativeEvent.isComposing) return;
		const faire = { Enter: enregistrer, Escape: enCours ? () => {} : abandonner }[evenement.key];
		if (faire === undefined) return;
		evenement.preventDefault();
		evenement.stopPropagation();
		faire();
	};
	const actuel = texteDe(phrase);
	return (
		<div ref={cadre} className="corriger-phrase">
			<Champ nom={T.PHRASE} valeur={brouillon.texte} quand={ecrire} lignes={3} max={PHRASE_CARACTERES} auClavier={surTouche} erreur={erreur?.message} aide={T.AIDE_CORRIGER} fige={enCours} />
			{(erreur?.code === 'change_ailleurs' || brouillon.avant !== actuel) && <p className="petit texte-libre">{fr(T.maintenant(actuel))}</p>}
			<div className="boutons">
				<Bouton genre="fort" enCours={enCours} onClick={enregistrer}>{T.ENREGISTRER}</Bouton>
				<Bouton disabled={enCours} onClick={abandonner}>{T.ABANDONNER}</Bouton>
			</div>
		</div>
	);
}
