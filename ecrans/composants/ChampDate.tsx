// La seule façon d'écrire un jour, seul ou avec son heure. Ce qui est écrit se lit à la française (textes/saisieDate.ts).
import { HEURE_EXEMPLE, HEURE_NOM, JOUR_EXEMPLE, ecrireHeure, ecrireJour, lireHeure, lireJour, type Moment, type Sens } from '../textes/saisieDate.ts';
import { Champ } from './Champ.tsx';
import { ChoixJour } from './ChoixJour.tsx';
import './champDate.css';

const CARACTERES = 40;

type Props = { nom: string; valeur: { jour: string; /** Absente : seul le jour se choisit. */ heure?: string }; quand: (suite: Partial<Moment>) => void; faux?: Partial<Moment>; aide?: string; fige?: boolean; sens?: Sens };

/** En quittant la saisie, ce qui a été compris s'écrit en entier : « 25/12 » devient « ven. 25 décembre 2026 ». */
export function ChampDate({ nom, valeur: { jour, heure }, quand, faux = {}, aide, fige, sens }: Props) {
	const redire = (quoi: keyof Moment, ecrit: string, compris: string | null) => { if (compris !== null && compris !== ecrit) quand({ [quoi]: compris }); };
	const lu = lireJour(jour, sens);
	const lue = lireHeure(heure ?? '');
	const champJour = (
		<Champ nom={nom} valeur={jour} quand={(suite) => quand({ jour: suite })} max={CARACTERES} exemple={JOUR_EXEMPLE} aide={aide} erreur={faux.jour} fige={fige}
			quandQuitte={() => redire('jour', jour, lu && ecrireJour(lu))} bouton={<ChoixJour jour={lu} quand={(un) => quand({ jour: ecrireJour(un) })} fige={fige} />} />
	);
	if (heure === undefined) return champJour;
	return (
		<div className="champ-date">
			{champJour}
			<Champ nom={HEURE_NOM} valeur={heure} quand={(suite) => quand({ heure: suite })} max={CARACTERES} exemple={HEURE_EXEMPLE} erreur={faux.heure} fige={fige} quandQuitte={() => redire('heure', heure, lue && ecrireHeure(lue))} />
		</div>
	);
}
