// Les deux choix du lecteur : les zones que les applis cachent, et le format du montage.
import { Smartphone } from 'lucide-react';
import { Menu } from '../../composants/Menu.tsx';
import type { Montage } from '../../plateforme/contrat/Montage.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { RESEAUX as NOMS } from '../../textes/francais.ts';
import * as T from '../../textes/reglagesMontage.ts';
import { CONNUS } from '../video/controle/ZonesCachees.tsx';
import { Outil } from '../video/pistes/Outils.tsx';
import { PROPORTIONS, reglerFormat } from './reglages/regler.ts';
import type { EtatMontage } from './useMontage.ts';

/** Relevées dans les applis, où une vidéo remplit l'écran d'un téléphone. */
export const zonesConnues = ({ format }: Montage): boolean => format.proportions === '9:16';

export function MenuZones({ montage, montrees, montrer }: { montage: Montage; montrees: Reseau | null; montrer: (reseau: Reseau | null) => void }) {
	if (!zonesConnues(montage)) return <Outil icone={Smartphone} nom={T.ZONES} raison={T.ZONES_DEBOUT} faire={() => undefined} />;
	const entree = (reseau: Reseau | null, texte: string) => ({ cle: reseau ?? 'aucune', texte, coche: reseau === montrees, faire: () => montrer(reseau) });
	return <Menu nom={T.ZONES} icone={Smartphone} bulle actif={montrees !== null} sections={[{ titre: T.ZONES, unSeul: true, entrees: [entree(null, T.AUCUNE_ZONE), ...CONNUS.map(({ reseau }) => entree(reseau, NOMS[reseau]))] }]} />;
}

export function MenuFormat({ montage: { vu, actuel, faire } }: { montage: EtatMontage }) {
	const { proportions } = vu.montage.format;
	if (vu.lecture_seule) return <span className="discret">{proportions}</span>;
	return <Menu nom={T.FORMAT} texte={proportions} bulle sections={[{ titre: T.FORMAT, unSeul: true, entrees: PROPORTIONS.map((une) => ({ cle: une, texte: une, coche: une === proportions, faire: () => faire('format', reglerFormat({ proportions: une })(actuel().montage)) })) }]} />;
}
