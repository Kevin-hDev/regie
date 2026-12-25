import type { LucideIcon } from 'lucide-react';
import { Inbox, LoaderCircle, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';
import type { EtatLecture } from '../donnees/useLecture.ts';
import { LECTURE, LECTURE_LONGUE, PEUT_ETRE_ANCIEN, REESSAYER, depuisLaDerniereLecture } from '../textes/etats.ts';
import { fr } from '../textes/francais.ts';
import { Bouton } from './Bouton.tsx';
import './zone.css';

/** Une phrase à la place d'un contenu, avec ce qu'on peut faire. */
export function Message({ icone: Icone = Inbox, texte, action, tourne = false }: { icone?: LucideIcon; texte: string; action?: ReactNode; tourne?: boolean }) {
	return <div className="message"><Icone className={`icone ${tourne ? 'tourne' : ''}`} aria-hidden /><p>{fr(texte)}</p>{action}</div>;
}

/** Une phrase courte au-dessus d'un contenu qui reste utilisable. */
export function Bandeau({ icone: Icone = TriangleAlert, texte, action }: { icone?: LucideIcon; texte: string; action?: ReactNode }) {
	return <div className="bandeau"><Icone className="icone petite" aria-hidden /><p>{fr(texte)}</p>{action}</div>;
}

type Props = { etat: EtatLecture; vide: boolean; siVide: ReactNode; reessayer?: () => void; children: ReactNode };

/** Une zone qui attend des données : en cours, en panne, vide, ou avec son contenu, qui ne s'efface jamais pendant un rechargement. */
export function Zone({ etat: { confirme, lent, erreur }, vide, siVide, reessayer, children }: Props) {
	const action = reessayer && erreur?.code !== 'introuvable' && <Bouton onClick={reessayer}>{REESSAYER}</Bouton>;
	if (!vide) {
		return (
			<>
				{erreur ? <Bandeau texte={depuisLaDerniereLecture(erreur.message)} action={action} /> : lent && <Bandeau texte={PEUT_ETRE_ANCIEN} action={action} />}
				{children}
			</>
		);
	}
	if (erreur) return <Message icone={TriangleAlert} texte={erreur.message} action={action} />;
	if (!confirme) return <Message icone={LoaderCircle} tourne texte={lent ? LECTURE_LONGUE : LECTURE} action={lent && action} />;
	return typeof siVide === 'string' ? <Message texte={siVide} /> : siVide;
}
