import type { LucideIcon } from 'lucide-react';
import { Inbox, LoaderCircle, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';
import type { ErreurPlateforme } from '../plateforme/plateforme.ts';
import { fr } from '../textes/francais.ts';
import { Bouton } from './Bouton.tsx';
import './zone.css';

type Etat = { confirme: boolean; lent: boolean; erreur: ErreurPlateforme | null };

/** Une phrase à la place d'un contenu, avec ce qu'on peut faire. */
export function Message({ icone: Icone = Inbox, texte, action, tourne = false }: { icone?: LucideIcon; texte: string; action?: ReactNode; tourne?: boolean }) {
	return <div className="message"><Icone className={`icone ${tourne ? 'tourne' : ''}`} aria-hidden /><p>{fr(texte)}</p>{action}</div>;
}

/** Une phrase courte au-dessus d'un contenu qui reste utilisable. */
export function Bandeau({ texte, action }: { texte: string; action?: ReactNode }) {
	return <div className="bandeau"><TriangleAlert className="icone petite" aria-hidden /><p>{fr(texte)}</p>{action}</div>;
}

type Props = { etat: Etat; vide: boolean; siVide: ReactNode; reessayer?: () => void; children: ReactNode };

/** Une zone qui attend des données : en cours, en panne, vide, ou avec son contenu, qui ne s'efface jamais pendant un rechargement. */
export function Zone({ etat: { confirme, lent, erreur }, vide, siVide, reessayer, children }: Props) {
	const action = reessayer && erreur?.code !== 'absente' && <Bouton onClick={reessayer}>Réessayer</Bouton>;
	if (!vide) {
		return (
			<>
				{erreur ? <Bandeau texte={`${erreur.message} Ce que tu vois date de la dernière lecture.`} action={action} /> : lent && <Bandeau texte="Les données de Claude tardent : ce que tu vois peut être ancien." action={action} />}
				{children}
			</>
		);
	}
	if (erreur) return <Message icone={TriangleAlert} texte={erreur.message} action={action} />;
	if (!confirme) return <Message icone={LoaderCircle} tourne texte={lent ? 'Les données de Claude ne répondent pas encore. Vérifie ta connexion.' : 'Lecture en cours…'} action={lent && action} />;
	return typeof siVide === 'string' ? <Message texte={siVide} /> : siVide;
}
