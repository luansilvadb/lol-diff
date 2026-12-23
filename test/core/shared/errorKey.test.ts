import { describe, expect, it } from 'vitest';
import { errorKey } from '../../../src/core/shared/errorKey';
import en from '../../../src/lang/en.json';
import pt from '../../../src/lang/pt-BR.json';

const cases: [string, string][] = [
  ['LCU 500 /lol-perks/v1/pages', 'error.client'],
  ['LCU not connected', 'error.client'],
  ['LCU 404 /lol-champ-select/v1/session/my-selection', 'error.champSelect'],
  ['error sending request for url (https://127.0.0.1:5000/lol-perks/v1/pages)', 'error.client'],
  ['HTTP 404 for https://ddragon.leagueoflegends.com/cdn/x.json', 'error.server'],
  ['error sending request for url (https://github.com/x)', 'error.offline'],
  ['Failed to fetch', 'error.offline'],
  ['Uma tentativa de conexão falhou. (os error 10060)', 'error.offline'],
  ['The system cannot find the file specified. (os error 2)', 'error.missing'],
  ['O sistema não pode encontrar o caminho especificado. (os error 3)', 'error.missing'],
  ['Access is denied. (os error 5)', 'error.denied'],
  ['The media is write protected. (os error 19)', 'error.readOnly'],
  ['O arquivo já está sendo usado por outro processo. (os error 32)', 'error.inUse'],
  ['Another process has locked a portion of the file. (os error 33)', 'error.inUse'],
  ['The disk is full. (os error 39)', 'error.disk'],
  ['There is not enough space on the disk. (os error 112)', 'error.disk'],
  // A number nobody has an advice for gets the honest generic one, not one about the disk.
  ['The parameter is incorrect. (os error 87)', 'error.unknown'],
  ['Cannot create a file when that file already exists. (os error 183)', 'error.unknown'],
  // Only the whole number counts.
  ['(os error 23)', 'error.unknown'],
  ['(os error 50)', 'error.unknown'],
  ['(os error 1120)', 'error.unknown'],
  ['something nobody expected', 'error.unknown'],
];

describe('errorKey', () => {
  it.each(cases)('advises about "%s"', (message, key) => {
    expect(errorKey(message)).toBe(key);
  });

  it('trusts the Windows number over a folder name that reads like a network error', () => {
    expect(errorKey('D:\\network\\LoL Diff: Access is denied. (os error 5)')).toBe('error.denied');
  });

  it('has an advice in both languages for every answer', () => {
    for (const [, key] of cases) {
      expect(pt).toHaveProperty([key]);
      expect(en).toHaveProperty([key]);
    }
  });
});
