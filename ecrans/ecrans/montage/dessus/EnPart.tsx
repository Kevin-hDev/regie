import { Curseur } from '../../../composants/Curseur.tsx';
import { pourCent } from '../../../textes/reglagesMontage.ts';

type Props = { nom: string; valeur: number; min?: number; max: number; quand: (valeur: number) => void };

/** Un curseur en pour cent : de la taille des lettres, le plus souvent. */
export const EnPart = ({ nom, valeur, min = 0, max, quand }: Props) => <Curseur nom={nom} valeur={valeur} min={min} max={max} pas={0.01} texte={pourCent(valeur)} quand={quand} />;
