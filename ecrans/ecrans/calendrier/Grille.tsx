// Les jours du mois ou de la semaine. Une sortie prévue se glisse sur un autre jour, ou s'y déplace avec Alt et les flèches.
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { useTirer } from '../../composants/useTirer.ts';
import { cleSortie, type Sortie } from '../../donnees/sorties.ts';
import type { useSorties } from '../../donnees/useSorties.ts';
import { EN_LIGNE_FIGEE, HEURE_SAUTEE } from '../../textes/calendrier.ts';
import { fr } from '../../textes/francais.ts';
import { deplacerAu, jourVoisin, joursAffiches, memeMois, midi, type Jour, type Periode } from '../../textes/jours.ts';
import { cleJour, jourCourt } from '../../textes/temps.ts';
import { Carte } from './Carte.tsx';
import { Case } from './Case.tsx';

const SEMAINE = 7;

type Props = { sorties: Sortie[]; jour: Jour; periode: Periode; maintenant: number; montrer: (jour: Jour) => void; poser: (jour: Jour) => void } & Pick<ReturnType<typeof useSorties>, 'planifier' | 'enRoute'>;

export function Grille({ sorties, jour, periode, maintenant, montrer, poser, planifier, enRoute }: Props) {
	const dire = useAvis();
	const zone = useRef<HTMLDivElement>(null);
	const jours = joursAffiches(jour, periode);
	const aujourdhui = cleJour(maintenant);
	// `Map.groupBy` manque au Safari d'un macOS 14 jamais mis à jour.
	const parJour = useMemo(() => {
		const rangees = new Map<Jour, Sortie[]>();
		for (const sortie of sorties) rangees.set(cleJour(sortie.le), [...(rangees.get(cleJour(sortie.le)) ?? []), sortie]);
		return rangees;
	}, [sorties]);
	const [choisi, setChoisi] = useState<Jour | null>(null);
	const enVue = [choisi, aujourdhui, jour].find((un) => un !== null && jours.includes(un) && (periode === 'semaine' || un === choisi || memeMois(un, jour))) ?? jour;
	/** Où le clavier doit aller dès que l'écran le montre : un jour, ou la sortie qu'on vient d'y mettre. */
	const aSuivre = useRef<{ jour: Jour; cle?: string } | null>(null);

	useEffect(() => {
		if (aSuivre.current === null) return;
		const { jour: vers, cle } = aSuivre.current;
		if (cle !== undefined && !parJour.get(vers)?.some((une) => une.cle === cle)) return;
		const place = zone.current?.querySelector(`[data-cible="${vers}"]`);
		if (!place) return;
		aSuivre.current = null;
		const sortie = [...place.querySelectorAll<HTMLElement>('[data-sortie]')].find(({ dataset }) => dataset.sortie === cle);
		// Une sortie rangée derrière « + 3 autres » n'est pas à l'écran.
		(sortie ?? place.querySelector<HTMLElement>(cle === undefined ? '[data-jour]' : '[data-reste]'))?.focus();
	});
	// Un mois chargé dépasse de l'écran : on y arrive avec aujourd'hui sous les yeux.
	useEffect(() => { zone.current?.querySelector('[aria-current="date"]')?.scrollIntoView({ block: 'nearest' }); }, [jour, periode]);
	const suivre = (vers: Jour, cle?: string) => {
		aSuivre.current = { jour: vers, cle };
		setChoisi(vers);
		if (!jours.includes(vers)) montrer(vers);
	};

	const deplacer = async ({ video, le, reseaux }: Sortie, vers: Jour, auClavier = false) => {
		if (enRoute.includes(video.id) || cleJour(le) === vers) return;
		const suivant = deplacerAu(le, vers);
		if (suivant === null) return dire(HEURE_SAUTEE, { erreur: true });
		if (await planifier(video.id, reseaux, suivant) && auClavier) suivre(vers, cleSortie(video.id, suivant, false));
	};
	const { tirage, prendre } = useTirer<Sortie>((sortie, cible) => void deplacer(sortie, cible));
	const tire = tirage !== null;
	useEffect(() => {
		// Une liste ouverte par-dessus cacherait les jours où poser ce qu'on tire.
		if (tire) for (const couche of zone.current?.querySelectorAll<HTMLElement>('[popover]') ?? []) couche.hidePopover();
	}, [tire]);

	const surTouche = (evenement: KeyboardEvent) => {
		const cible = evenement.target as Element;
		const depart = cible.closest('[data-cible]')?.getAttribute('data-cible');
		const vers = depart && jourVoisin(depart, evenement.key);
		if (!vers || evenement.metaKey || evenement.ctrlKey || evenement.shiftKey) return;
		// Alt + flèche est aussi le retour arrière du navigateur.
		evenement.preventDefault();
		if (!evenement.altKey) return suivre(vers);
		const cle = cible.getAttribute('data-sortie');
		const sortie = parJour.get(depart)?.find((une) => une.cle === cle);
		if (sortie?.enLigne) return dire(EN_LIGNE_FIGEE);
		if (sortie) void deplacer(sortie, vers, true);
	};

	return (
		<>
			<div ref={zone} className="grille-jours" data-periode={periode} data-tire={tire || undefined} onKeyDown={surTouche}>
				{jours.slice(0, SEMAINE).map((un) => <span key={un} className="nom-jour" aria-hidden>{jourCourt(midi(un))}</span>)}
				{jours.map((un) => (
					<Case key={un} jour={un} sorties={parJour.get(un) ?? []} entiere={periode === 'semaine'} ailleurs={periode === 'mois' && !memeMois(un, jour)} aujourdhui={un === aujourdhui} vise={tirage?.sur === un} choisi={un === enVue} poser={() => { setChoisi(un); poser(un); }}
						carte={(sortie) => <Carte key={sortie.cle} sortie={sortie} maintenant={maintenant} auClavier={un === enVue} enRoute={enRoute.includes(sortie.video.id)} prendre={prendre} />} />
				))}
			</div>
			{tirage && <div className="fantome" style={{ left: tirage.x, top: tirage.y }} aria-hidden>{fr(tirage.objet.video.titre)}</div>}
		</>
	);
}
