// The current translator: replaced when the language or the names of the database change, so
// components using useT re-render with the new texts.
import { DEFAULT_LANGUAGE } from '../../core/data/locales.ts';
import { Store } from '../lib/Store.ts';
import { Translator } from './Translator.ts';

export class I18nService {
  readonly store = new Store<{ translator: Translator }>({ translator: new Translator(DEFAULT_LANGUAGE) });
  private champion: (id: string) => string = (id) => id;
  private effect: (item: number, place: number) => string = String;

  private publish(lang: string) {
    this.store.set({ translator: new Translator(lang, (id) => this.champion(id), (item, place) => this.effect(item, place)) });
  }

  setLanguage(lang: string) {
    document.documentElement.lang = lang;
    this.publish(lang);
  }

  // The names of champions and of what items do in the current language, once the database is loaded.
  setNames(champion: (id: string) => string, effect: (item: number, place: number) => string) {
    Object.assign(this, { champion, effect });
    this.publish(this.store.get().translator.lang);
  }

  get t() { return this.store.get().translator.t; }
}
