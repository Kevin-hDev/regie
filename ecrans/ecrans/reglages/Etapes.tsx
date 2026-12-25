// Les listes d'étapes : les noms, l'ordre, et ce qu'il faut avoir pour sortir de chacune.
import { ArrowDown, ArrowUp, GripVertical, Plus, Trash2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Menu } from '../../composants/Menu.tsx';
import { useTirer } from '../../composants/useTirer.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { ETAPES_MAX, ETAPES_MIN, LISTES_MAX, NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { AIDE_ETAPES, AJOUTER_ETAPE, AJOUTER_LISTE, AU_MOINS, AU_PLUS, ETAPES, ETAPES_CHANGEES, EXIGENCES, NOM_LISTE, NOUVELLE_ETAPE, NOUVELLE_LISTE, POUR_SORTIR, descendre, exigences, monter, nomEtapeSaisie, retirerEtape, retirerListe } from '../../textes/reglages.ts';
import { basculerExigence, changerEtapes, changerListe, deplacer } from './modifierListes.ts';

/** Un nom qui s'enregistre en quittant le champ ou avec Entrée ; vide, il revient à ce qu'il était. Échap aussi. */
function Saisie({ nom, valeur, quand }: { nom: string; valeur: string; quand: (valeur: string) => void }) {
	return (
		<input className="saisie" type="text" autoComplete="off" maxLength={NOM_CARACTERES} aria-label={fr(nom)} defaultValue={valeur}
			onBlur={({ target }) => {
				const saisi = target.value.trim();
				if (saisi === '') target.value = valeur;
				else if (saisi !== valeur) quand(saisi);
			}}
			onKeyDown={({ key, currentTarget }) => {
				if (key === 'Escape') currentTarget.value = valeur;
				if (key === 'Enter' || key === 'Escape') currentTarget.blur();
			}} />
	);
}

/** `vide` : la liste de départ que Régie propose pour une nouvelle liste. */
export function Etapes({ listes, vide }: { listes: ListeEtapes[]; vide: ListeEtapes | undefined }) {
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const [erreur, setErreur] = useState<string | null>(null);
	// Après un refus, les champs reprennent ce que Régie a gardé.
	const [refus, setRefus] = useState(0);
	const changer = async (suite: ListeEtapes[], ensuite?: () => void) => {
		setErreur(null);
		try {
			direAvecAnnuler(ETAPES_CHANGEES, await agir({ type: 'changer_listes', listes: suite }));
			ensuite?.();
		} catch (cause) {
			setErreur(enErreur(cause).message);
			setRefus((avant) => avant + 1);
		}
	};
	const { tirage, prendre } = useTirer<{ liste: string; rang: number }>(({ liste, rang }, cible) => {
		const [vers, place] = cible.split(':');
		if (vers === liste) void changer(changerEtapes(listes, liste, (etapes) => deplacer(etapes, rang, Number(place))));
	});
	// Au bord, la flèche dont on se sert disparaît avec le clavier : celle qui reste sur la ligne le reprend.
	const auBord = useRef<Element | null>(null);
	useEffect(() => {
		const ligne = auBord.current;
		if (ligne === null || ligne.contains(document.activeElement)) return;
		auBord.current = null;
		if (document.activeElement === document.body) ligne.querySelector<HTMLElement>('.fleche')?.focus();
	});
	/** Une ligne s'en va : le clavier passe au nom de sa voisine. */
	const retirer = (ligne: Element, suite: ListeEtapes[]) => void changer(suite, garderClavier(ligne, chezLesVoisines(ligne, '.saisie')));
	const nouvelle = (depart: ListeEtapes): ListeEtapes => ({ id: crypto.randomUUID(), nom: NOUVELLE_LISTE, etapes: depart.etapes.map((etape) => ({ ...etape, id: crypto.randomUUID() })) });

	return (
		<section aria-label={ETAPES}>
			<h2>{ETAPES}</h2>
			<p className="discret petit">{fr(AIDE_ETAPES)}</p>
			{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
			{listes.map((liste) => (
				<div className="liste-etapes" key={liste.id} role="group" aria-label={fr(liste.nom)}>
					<div className="liste-tete">
						<Saisie key={`${liste.nom}-${refus}`} nom={NOM_LISTE} valeur={liste.nom} quand={(nom) => changer(changerListe(listes, liste.id, (avant) => ({ ...avant, nom })))} />
						{listes.length > 1 && <BoutonIcone icone={Trash2} nom={retirerListe(liste.nom)} onClick={({ currentTarget }) => retirer(currentTarget.closest('.liste-etapes')!, listes.filter(({ id }) => id !== liste.id))} />}
					</div>
					<ol className="rangees">
						{liste.etapes.map((etape, rang) => {
							const bouger = (vers: number, fleche: Element) => {
								const bord = vers === 0 || vers === liste.etapes.length - 1;
								auBord.current = bord && document.activeElement === fleche ? fleche.closest('li') : null;
								void changer(changerEtapes(listes, liste.id, (etapes) => deplacer(etapes, rang, vers)));
							};
							return (
								<li key={etape.id} data-cible={`${liste.id}:${rang}`} data-vise={tirage?.sur === `${liste.id}:${rang}` || undefined}>
									<span className="prise" aria-hidden onPointerDown={(evenement) => prendre(evenement, { liste: liste.id, rang })}><GripVertical className="icone petite" /></span>
									<Saisie key={`${etape.nom}-${refus}`} nom={nomEtapeSaisie(rang + 1)} valeur={etape.nom} quand={(nom) => changer(changerEtapes(listes, liste.id, (etapes) => etapes.map((une) => (une.id === etape.id ? { ...une, nom } : une))))} />
									<Menu nom={`${POUR_SORTIR} (${etape.nom})`} texte={exigences(etape.exigences)}
										sections={[{ titre: POUR_SORTIR, entrees: (Object.keys(EXIGENCES) as Exigence[]).map((une) => ({ cle: une, texte: EXIGENCES[une], coche: etape.exigences.includes(une), faire: () => changer(changerEtapes(listes, liste.id, (etapes) => etapes.map((autre) => (autre.id === etape.id ? { ...autre, exigences: basculerExigence(autre.exigences, une) } : autre)))) })) }]} />
									{rang > 0 ? <BoutonIcone icone={ArrowUp} className="fleche" nom={monter(etape.nom)} onClick={({ currentTarget }) => bouger(rang - 1, currentTarget)} /> : <span className="vide-rond" />}
									{rang < liste.etapes.length - 1
										? <BoutonIcone icone={ArrowDown} className="fleche" nom={descendre(etape.nom)} onClick={({ currentTarget }) => bouger(rang + 1, currentTarget)} />
										: <span className="vide-rond" />}
									{liste.etapes.length > ETAPES_MIN ? <BoutonIcone icone={Trash2} nom={retirerEtape(etape.nom)} onClick={({ currentTarget }) => retirer(currentTarget.closest('li')!, changerEtapes(listes, liste.id, (etapes) => etapes.filter(({ id }) => id !== etape.id)))} /> : <span className="vide-rond" />}
								</li>
							);
						})}
					</ol>
					{liste.etapes.length <= ETAPES_MIN && <p className="discret petit">{fr(AU_MOINS)}</p>}
					{liste.etapes.length < ETAPES_MAX
						? <Bouton genre="lien" icone={Plus} onClick={() => changer(changerEtapes(listes, liste.id, (etapes) => [...etapes, { id: crypto.randomUUID(), nom: NOUVELLE_ETAPE, exigences: [] }]))}>{AJOUTER_ETAPE}</Bouton>
						: <p className="discret petit">{fr(AU_PLUS)}</p>}
				</div>
			))}
			{vide && listes.length < LISTES_MAX && <div className="boutons"><Bouton icone={Plus} onClick={() => changer([...listes, nouvelle(vide)])}>{AJOUTER_LISTE}</Bouton></div>}
		</section>
	);
}
