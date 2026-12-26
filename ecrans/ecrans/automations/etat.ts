// Où en est une automation. Ce qu'une note en disait ne compte plus quand Fewchat ne la montre pas.
import type { AutomationVue } from '../../plateforme/contrat/AutomationVue.ts';
import * as T from '../../textes/automations.ts';

const disparue = ({ origine }: AutomationVue): boolean => origine.type === 'notee' && origine.disparue;
export const enService = (vue: AutomationVue): boolean => vue.contenu.etat === 'en_service' && !disparue(vue);
export const nomEtat = (vue: AutomationVue): string => (disparue(vue) ? T.DISPARUE : T.ETATS[vue.contenu.etat]);
