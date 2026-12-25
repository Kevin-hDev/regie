// Les passages où l'image ne bouge pas, marqués sur la règle du temps. Un clic y mène, et ouvre ce qu'on peut en dire.
import { Pause } from 'lucide-react';
import { useLayoutEffect, useRef, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { PassageVu } from '../../../plateforme/contrat/PassageVu.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { imageArretee } from '../../../textes/controle.ts';
import { NE_PLUS_REFAIRE, PHRASE_FIGE } from '../../../textes/erreurs.ts';
import * as T from '../../../textes/figes.ts';
import { fr } from '../../../textes/francais.ts';
import { NePlusRefaire } from '../../erreurs/NePlusRefaire.tsx';
import { seuilPour } from '../../erreurs/seuil.ts';
import { placer } from './figes.ts';
import './figes.css';

type Props = { video: Id; figes: PassageVu[]; dureeS: number; montrer: (secondes: number) => void };

export function Figes({ video, figes, dureeS, montrer }: Props) {
	const bande = useRef<HTMLDivElement>(null);
	const [taille, setTaille] = useState({ largeur: 0, prise: 0 });
	const [note, setNote] = useState<PassageVu | null>(null);
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	useLayoutEffect(() => {
		const mesurer = () => setTaille({ largeur: bande.current!.clientWidth, prise: bande.current!.clientHeight });
		const veille = new ResizeObserver(mesurer);
		mesurer();
		veille.observe(bande.current!);
		return () => veille.disconnect();
	}, []);
	const vouloir = ({ debut_s, fin_s }: PassageVu, voulu: boolean) => {
		aSonTour(video, () => agir({ type: 'vouloir', video, passage: { debut_s, fin_s }, voulu }))
			.then((fait) => direAvecAnnuler(voulu ? T.NOTE_VOULU : T.PLUS_VOULU, fait), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	};
	const places = placer(figes, dureeS, taille.largeur, taille.prise);
	return (
		<div ref={bande} className="figes" role="group" aria-label={fr(T.IMAGES_ARRETEES)}>
			{figes.map((passage, rang) => {
				const phrase = imageArretee(passage.debut_s, passage.fin_s);
				return (
					<Menu key={passage.debut_s} nom={passage.voulu ? T.voulue(phrase) : phrase} icone={Pause} bulle classe="fige" actif={passage.voulu} style={{ left: places[rang].gauche, width: places[rang].large }} auClic={() => montrer(passage.debut_s)}
						sections={[{ titre: phrase, entrees: [{ cle: 'voulu', texte: T.VOULU, coche: passage.voulu, faire: () => vouloir(passage, !passage.voulu) }] }, { entrees: [{ cle: 'refaire', texte: NE_PLUS_REFAIRE, faire: () => setNote(passage) }] }]} />
				);
			})}
			{note && <NePlusRefaire depart={{ phrase: PHRASE_FIGE, exemple: { video, instant_s: note.debut_s }, verification: { type: 'fige', des_s: seuilPour(note.fin_s - note.debut_s) } }} fermer={() => setNote(null)} />}
		</div>
	);
}
