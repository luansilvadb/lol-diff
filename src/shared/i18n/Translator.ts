// Translation keys -> texts. Params are interpolated as {name}; the {champ} and {enemy} params
// hold a champion id and are rendered as the champion's localized name, and {effect} an item whose
// effect in the `place` that comes with it is named. Numbers are written with the language's
// separators; anything already formatted comes as a string and stays as it is.
import en from '../../lang/en.json';
import ptBR from '../../lang/pt-BR.json';

export type Dictionary = Record<string, string>;
export type Params = Record<string, string | number | null | undefined>;

// The order is the one of the language selector.
const LANGUAGES: Record<string, Dictionary> = { 'pt-BR': ptBR, en };
export const LANGUAGE_CODES = Object.keys(LANGUAGES);

export class Translator {
  readonly lang: string;
  private readonly dict: Dictionary;

  constructor(
    lang: string, private readonly champName: (id: string) => string = (id) => id,
    private readonly effectName: (item: number, place: number) => string = String,
  ) {
    this.lang = LANGUAGES[lang] ? lang : 'en';
    this.dict = LANGUAGES[this.lang];
  }

  t = (key: string, params: Params = {}): string => {
    const text = this.dict[key] ?? en[key as keyof typeof en] ?? key;
    return text.replace(/\{(\w+)\}/g, (m, name: string) => {
      if (!(name in params)) return m;
      const value = params[name];
      if (name === 'champ' || name === 'enemy') return this.champName(String(value));
      if (name === 'effect' && typeof params.place === 'number') return this.effectName(Number(value), params.place);
      return typeof value === 'number' ? value.toLocaleString(this.locale) : String(value);
    });
  };

  // The locale for dates and numbers.
  get locale() { return this.lang === 'pt-BR' ? 'pt-BR' : 'en-GB'; }
}
