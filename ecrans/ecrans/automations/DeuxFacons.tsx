// Les deux façons de remplir la liste, au choix de l'utilisateur : son IA, ou Régie qui lit Fewchat elle-même.
import type { FewchatVu } from '../../plateforme/contrat/FewchatVu.ts';
import * as T from '../../textes/automations.ts';
import { ParTonIa } from '../facons/ParTonIa.tsx';
import { ConnexionFewchat } from './ConnexionFewchat.tsx';
import type { LectureFewchat } from './useFewchat.ts';

export function DeuxFacons({ fewchat, lecture, connecter }: { fewchat: FewchatVu; lecture: LectureFewchat; connecter: () => void }) {
	return (
		<div className="facons">
			<ParTonIa texte={T.IA.texte} demande={T.IA.demande} />
			<ConnexionFewchat fewchat={fewchat} lecture={lecture} connecter={connecter} />
		</div>
	);
}
