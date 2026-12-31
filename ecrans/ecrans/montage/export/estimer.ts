// Ce que la feuille annonce avant l'export. Les tailles et les débits viennent du moteur.
import { DEBIT_SON, DEBIT_WAV } from '../../../plateforme/contrat/bornes.ts';
import { CADRES, DEBITS, IMAGES_LENTES } from '../../../plateforme/contrat/exports.ts';
import type { FormatExport } from '../../../plateforme/contrat/FormatExport.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { QualiteExport } from '../../../plateforme/contrat/QualiteExport.ts';
import type { TailleExport } from '../../../plateforme/contrat/TailleExport.ts';

export function estimer({ format }: Montage, dureeS: number, { taille, imagesParS, qualite }: { taille: TailleExport; imagesParS: number; qualite: QualiteExport }): { largeur: number; hauteur: number; octets: number } {
	const [largeur, hauteur] = CADRES[taille][format.proportions];
	const debit = DEBITS[taille][qualite][imagesParS > IMAGES_LENTES ? 1 : 0];
	return { largeur, hauteur, octets: Math.round(((debit + DEBIT_SON) * dureeS) / 8) };
}

export const poidsDuSon = (format: Exclude<FormatExport, 'video'>, dureeS: number): number => Math.round(((format === 'wav' ? DEBIT_WAV : DEBIT_SON) * dureeS) / 8);
