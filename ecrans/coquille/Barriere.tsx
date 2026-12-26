// Un écran qui tombe en panne n'emporte pas la fenêtre : la barre reste, et les autres écrans s'ouvrent.
import { TriangleAlert } from 'lucide-react';
import { Component, type ErrorInfo, type ReactNode } from 'react';
import { Bouton } from '../composants/Bouton.tsx';
import { Message } from '../composants/Zone.tsx';
import { ECRAN_EN_PANNE, PANNE, REESSAYER } from '../textes/etats.ts';
import { Ecran } from './Ecran.tsx';

type Props = { /** Où l'on est : en changer oublie la panne. */ adresse: string; children: ReactNode };

/** React n'attrape les pannes d'affichage que par une classe. */
export class Barriere extends Component<Props, { enPanne: boolean }> {
	override state = { enPanne: false };

	static getDerivedStateFromError() { return { enPanne: true }; }

	override componentDidCatch(erreur: unknown, { componentStack }: ErrorInfo) { console.error('Écran en panne', this.props.adresse, erreur, componentStack); }

	// Pas de `key` sur l'adresse : elle remonterait l'écran entier à chaque réglage qui s'y note.
	override componentDidUpdate({ adresse }: Props) { if (this.state.enPanne && adresse !== this.props.adresse) this.setState({ enPanne: false }); }

	override render() {
		if (!this.state.enPanne) return this.props.children;
		return <Ecran titre={PANNE} sansAide><Message icone={TriangleAlert} texte={ECRAN_EN_PANNE} action={<Bouton onClick={() => this.setState({ enPanne: false })}>{REESSAYER}</Bouton>} /></Ecran>;
	}
}
