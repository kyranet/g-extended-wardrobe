import { writable } from 'svelte/store';

const LOCAL_KEY = 'figures';

export interface SavedLook {
  figure: string;
  gender: 'm' | 'f';
}

function loadFigures(): SavedLook[] {
  try {
    return JSON.parse(localStorage.getItem(LOCAL_KEY) ?? '[]');
  } catch {
    return [];
  }
}

export const wardrobe = writable<SavedLook[]>(loadFigures());
wardrobe.subscribe((value) => {
  localStorage.setItem(LOCAL_KEY, JSON.stringify(value));
});
