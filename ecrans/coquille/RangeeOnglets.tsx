// La rangée d'onglets, en haut de la fenêtre. Une liste de boutons : un `role="tab"` n'a pas le droit de contenir sa croix.
import { Plus, X } from 'lucide-react';
import { useLayoutEffect, useRef, type KeyboardEvent, type WheelEvent } from 'react';
import { flushSync } from 'react-dom';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { useLecture } from '../donnees/useLecture.ts';
import { fr } from '../textes/francais.ts';
import { NOUVEL_ONGLET, ONGLETS, fermerOnglet } from '../textes/onglets.ts';
import { avecCommande } from '../textes/raccourcis.ts';
import { nommer } from './nomOnglet.ts';
import { choisirOnglet, useOnglets } from './onglets.ts';
import { changerDeRang, useDeplacerOnglet } from './useDeplacerOnglet.ts';
import { useGestesOnglets } from './useGestesOnglets.ts';
import './onglets.css';

/** Une souris sans molette de côté fait défiler la rangée avec la sienne. */
const surMolette = ({ currentTarget, deltaX, deltaY }: WheelEvent) => { if (deltaX === 0) currentTarget.scrollLeft += deltaY; };

export function RangeeOnglets() {
	const { onglets, choisi } = useOnglets();
	const { ouvrir, fermer } = useGestesOnglets();
	const videos = useLecture({ type: 'videos' }).donnees;
	const atelier = useLecture({ type: 'demarrage' }).donnees?.atelier;
	const liste = useRef<HTMLUListElement>(null);
	const { enCours, prendreOnglet, styleDe } = useDeplacerOnglet(liste, onglets);
	const boutonChoisi = () => liste.current!.querySelector<HTMLElement>('[aria-current]');
	useLayoutEffect(() => { boutonChoisi()?.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }, [choisi, onglets.length]);
	const fermerIci = (id: string) => { flushSync(() => fermer!(id)); boutonChoisi()?.focus(); };
	const surTouche = (evenement: KeyboardEvent, id: string, rang: number) => {
		const { key, altKey, currentTarget } = evenement;
		if (fermer !== null && (key === 'Delete' || key === 'Backspace')) fermerIci(id);
		const sens = altKey ? Number(key === 'ArrowRight') - Number(key === 'ArrowLeft') : 0;
		if (sens === 0) return;
		// Sinon le navigateur revient à la page d'avant.
		evenement.preventDefault();
		if (onglets[rang + sens] !== undefined) changerDeRang(currentTarget.closest('li')!, id, rang + sens);
	};
	return (
		<nav className="onglets-fenetre" aria-label={ONGLETS} data-tauri-drag-region="deep">
			<ul ref={liste} onWheel={surMolette} data-tirage={enCours || undefined}>
				{onglets.map((onglet, rang) => {
					const { nom, icone: Icone, dossier } = nommer(onglet, videos, atelier);
					const ouvert = onglet.id === choisi;
					return (
						<li key={onglet.id} style={styleDe(rang)}>
							<Infobulle texte={dossier === null ? nom : `${nom} · ${dossier}`} siCoupe>
								<button type="button" aria-current={ouvert ? 'page' : undefined} onClick={() => choisirOnglet(onglet.id)} onPointerDown={(evenement) => prendreOnglet(evenement, onglet.id)} onKeyDown={(evenement) => surTouche(evenement, onglet.id, rang)}>
									<Icone className="icone petite" aria-hidden /><span className="coupe">{fr(nom)}</span>{dossier !== null && <> <span className="coupe dossier">{dossier}</span></>}
								</button>
							</Infobulle>
							{fermer !== null && <BoutonIcone icone={X} nom={fermerOnglet(nom)} touche={ouvert ? avecCommande('W') : undefined} onClick={() => fermerIci(onglet.id)} />}
						</li>
					);
				})}
			</ul>
			<BoutonIcone icone={Plus} nom={NOUVEL_ONGLET} touche={avecCommande('T')} onClick={() => ouvrir()} />
		</nav>
	);
}
