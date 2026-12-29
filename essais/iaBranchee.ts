// Une IA branchée sur le vrai moteur, par le programme « --ia » de Régie.
import { spawn } from 'node:child_process';
import path from 'node:path';
import { createInterface } from 'node:readline';
import { expect } from './page.ts';
import type { VraiBanc } from './vraiBanc.ts';

/** À donner au banc avant de le lancer : `reel.options = ['--programme-ia', PROGRAMME]`. */
export const PROGRAMME = path.resolve('target/debug/regie');

export async function brancher(reel: VraiBanc) {
	const { branchement } = await reel.agir<'ouvrir_porte_ia'>({ type: 'ouvrir_porte_ia', ouverte: true });
	const { command, args } = JSON.parse(branchement!.reglage).mcpServers.regie as { command: string; args: string[] };
	const processus = spawn(command, args, { stdio: ['pipe', 'pipe', 'inherit'] });
	const lignes = createInterface(processus.stdout)[Symbol.asyncIterator]();
	const dire = async (method: string, params: object) => {
		processus.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id: 1, method, params })}\n`);
		return JSON.parse((await lignes.next()).value as string).result;
	};
	await dire('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'essai', version: '1' } });
	const outil = async (name: string, args: object) => {
		const rendu = await dire('tools/call', { name, arguments: args });
		expect(rendu.isError, rendu.content[0].text).toBe(false);
		return JSON.parse(rendu.content[0].text);
	};
	return { outil, fermer: () => processus.stdin.end() };
}
