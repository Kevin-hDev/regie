// Un retour : son instant, son texte, son état, et ce qu'on peut en faire.
import { Check, Ellipsis } from 'lucide-react';
import { useRef, useState } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import { Etat } from '../../../composants/Etat.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { deuxPoints } from '../../../langue/ponctuation.ts';
import { NePlusRefaire } from '../../erreurs/NePlusRefaire.tsx';
import type { Retour } from '../../../plateforme/contrat/Retour.ts';
import { NE_PLUS_REFAIRE } from '../../../textes/erreurs.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/retours.ts';
import { horloge } from '../../../textes/temps.ts';
import { Reponse } from './Reponse.tsx';
import type { Retours } from './useRetours.ts';

export function UnRetour({ retour, retours }: { retour: Retour; retours: Retours }) {
	const [repondre, setRepondre] = useState(false);
	const [refaire, setRefaire] = useState(false);
	const ligne = useRef<HTMLLIElement>(null);
	const ouvert = retour.etat === 'ouvert';
	const geste = (texte: string, faire: () => void) => ({ cle: texte, texte, faire });
	return (
		<li ref={ligne} data-montre={retours.montre?.id === retour.id || undefined}>
			<button type="button" className="vers-retour" onClick={() => retours.montrer(retour)}>
				<span className="instant">{horloge(retour.instant_s, { dixieme: true })}</span>
				<span className="texte-libre">{retour.texte}</span>
			</button>
			<div className="suite-retour">
				<Etat {...T.ETATS[retour.etat]} />
				{retour.par === 'ia' && <span className="par-ia">{T.PAR_IA}</span>}
				<span className="pousse" />
				{ouvert && <BoutonIcone icone={Check} nom={T.FAIT} onClick={({ currentTarget }) => void retours.passer(retour, 'fait', garderClavier(currentTarget, [ligne.current!.querySelector<HTMLElement>('.bouton-menu')]))} />}
				<Menu nom={T.ACTIONS} icone={Ellipsis} sections={[{ entrees: [
					geste(T.CORRIGER, () => retours.corriger(retour)),
					...(ouvert ? [geste(T.FAIT_AVEC, () => setRepondre(true)), geste(T.CLORE, () => void retours.passer(retour, 'clos'))] : [geste(T.ROUVRIR, () => void retours.passer(retour, 'ouvert'))]),
					geste(NE_PLUS_REFAIRE, () => setRefaire(true)),
					geste(T.RETIRER, () => void retours.retirer(retour, garderClavier(ligne.current!, [...chezLesVoisines(ligne.current!, '.bouton-menu'), document.querySelector<HTMLElement>('.volet-retours .ecrire')]))),
				] }]} />
			</div>
			{retour.reponse !== null && <p className="reponse texte-libre"><span className="discret">{fr(deuxPoints(T.REPONSE, ''))}</span>{retour.reponse}{retour.reponse_par === 'ia' && <span className="par-ia">{T.PAR_IA}</span>}</p>}
			{repondre && <Reponse enCours={retours.enCours} fermer={() => setRepondre(false)} valider={(reponse) => retours.repondre(retour, reponse)} />}
			{refaire && <NePlusRefaire depart={{ phrase: retour.texte, exemple: { video: retours.video, instant_s: retour.instant_s }, verification: { type: 'a_regarder' } }} fermer={() => setRefaire(false)} />}
		</li>
	);
}
