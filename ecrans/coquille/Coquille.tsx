// La fenêtre : barre latérale repliable sur ordinateur et tablette, cinq onglets en bas sur téléphone.
import { ArrowLeft, ArrowRight, Ellipsis, PanelLeft } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Poignee } from '../composants/Poignee.tsx';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { Barre } from './Barre.tsx';
import { CoquilleContexte } from './Ecran.tsx';
import { entrerDansEcran } from './entrer.ts';
import { lien } from './route.ts';
import { TOUTES } from './rubriques.ts';
import { useEcran } from './useEcran.ts';
import './coquille.css';

const ONGLETS = ['accueil', 'videos/finir', 'calendrier', 'chiffres'].map((chemin) => TOUTES.find((rubrique) => rubrique.chemin === chemin)!);

const rubriqueOuverte = () => document.querySelector<HTMLElement>('.barre a[aria-current]');

export function Coquille({ chemin, rubrique, children }: { chemin: string; rubrique: string; children: ReactNode }) {
	const { telephone, tablette } = useEcran();
	const [garde, setGarde] = useState(() => lirePreference('barre') !== false);
	const [tiroir, setTiroir] = useState(false);
	const contenu = useRef<HTMLDivElement>(null);
	const ouverte = tablette ? tiroir : garde;
	const basculer = () => {
		if (tablette) return setTiroir(!tiroir);
		noterPreference('barre', !garde);
		setGarde(!garde);
	};
	const premier = useRef(true);
	/** Un clic ou Entrée dans la barre : le focus ira dans l'écran demandé. */
	const voulu = useRef(false);
	const abandonner = useRef(() => {});
	const entrer = () => { abandonner.current(); abandonner.current = entrerDansEcran(contenu.current!); };
	const rester = () => { setTiroir(false); entrer(); };
	useEffect(() => {
		abandonner.current();
		// ↑ et ↓ changent d'écran en laissant le focus dans la barre : le tiroir reste alors ouvert.
		if (voulu.current || document.activeElement?.closest('.barre') == null) setTiroir(false);
		// Après un changement d'écran, le clavier et le lecteur d'écran repartent du nouvel écran, pas du haut de la page.
		if (!premier.current && (voulu.current || document.activeElement === document.body)) entrer();
		// Le retour arrière change d'écran sans la barre : si elle a le clavier, il suit la rubrique ouverte.
		else if (document.activeElement?.matches('.barre a:not([aria-current])')) rubriqueOuverte()?.focus();
		premier.current = false;
		voulu.current = false;
	}, [chemin]);
	// Le tiroir passe devant l'écran : le clavier y va aussi.
	useEffect(() => { if (tiroir) (rubriqueOuverte() ?? document.querySelector<HTMLElement>('.barre a'))?.focus(); }, [tiroir]);
	const clicRubrique = (evenement: MouseEvent) => {
		const vers = (evenement.target as Element).closest('a')?.getAttribute('href');
		if (vers && !evenement.metaKey && !evenement.ctrlKey && !evenement.shiftKey && !evenement.altKey) {
			if (vers === lien(chemin)) rester();
			else voulu.current = true;
		}
	};
	// ← depuis une liste en lignes revient à la barre ; une grille s'en sert elle-même.
	const versLaBarre = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'ArrowLeft' || evenement.defaultPrevented || evenement.metaKey || evenement.ctrlKey || evenement.altKey || !(evenement.target as Element).closest('[role="listbox"]')) return;
		const ouverteEnBarre = rubriqueOuverte();
		if (ouverteEnBarre === null) return;
		evenement.preventDefault();
		ouverteEnBarre.focus();
	};

	return (
		<CoquilleContexte value={telephone ? null : { ouverte, basculer }}>
			<div className="appli" data-barre={!telephone && !tablette && garde}>
				{!telephone && (
					<div className="fenetre" data-tauri-drag-region>
						<BoutonIcone icone={PanelLeft} nom={ouverte ? 'Replier la barre' : 'Montrer la barre'} aria-expanded={ouverte} onClick={basculer} />
						<BoutonIcone icone={ArrowLeft} nom="Précédent" onClick={() => history.back()} />
						<BoutonIcone icone={ArrowRight} nom="Suivant" onClick={() => history.forward()} />
					</div>
				)}
				{!telephone && ouverte && <Barre rubrique={rubrique} flottante={tablette} quandFerme={rester} quandClic={clicRubrique} quandEntrer={rester} />}
				<div className="corps" ref={contenu} onKeyDown={versLaBarre}>{children}</div>
				{/* Un repère de page autour de la poignée, sans boîte : le lecteur d'écran ne la trouve pas hors de tout repère. */}
				{!telephone && !tablette && garde && (
					<section className="bord-barre" data-passe aria-label="Réglage de la barre latérale">
						<Poignee nom="Largeur de la barre latérale" garde="barre" variable="--barre" zone=".barre" vers="droite" min={140} max={320} />
					</section>
				)}
				{telephone && (
					<nav className="onglets" aria-label="Rubriques" onClick={clicRubrique}>
						{ONGLETS.map(({ chemin: vers, nom, icone: Icone }) => (
							<a key={vers} href={lien(vers)} aria-current={(vers.startsWith('videos') ? rubrique.startsWith('videos') : rubrique === vers) ? 'page' : undefined}><Icone className="icone" aria-hidden /><span>{vers.startsWith('videos') ? 'Vidéos' : nom}</span></a>
						))}
						<a href={lien('plus')} aria-current={['plus', 'catalogue', 'musiques', 'reglages'].includes(rubrique) ? 'page' : undefined}><Ellipsis className="icone" aria-hidden /><span>Plus</span></a>
					</nav>
				)}
			</div>
		</CoquilleContexte>
	);
}
