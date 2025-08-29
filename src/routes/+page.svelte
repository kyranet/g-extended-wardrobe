<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { wardrobe, type SavedLook } from '../lib/store';

  type CurrentLookUpdate = { figure: string; gender: 'm' | 'f' };

  let figure = $state('');
  let gender = $state<'m' | 'f'>('m');
  listen<CurrentLookUpdate>('current-look-update', (event) => {
    console.log('Current look updated:', event.payload);
    figure = event.payload.figure;
    gender = event.payload.gender;
  });

  let name = $state('');
  let greetMsg = $state('');

  async function greet(event: Event) {
    event.preventDefault();
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsg = await invoke('greet', { name });
  }

  function addFigure() {
    wardrobe.update((f) => [...f, { figure, gender }]);
  }

  async function useFigure(look: SavedLook) {
    await invoke('set_current_look', { figure: look.figure, gender: look.gender });
  }
</script>

<main class="container">
  <ul>
    {#if figure}
      <li>
        <img
          src={`https://www.habbo.com/habbo-imaging/avatarimage?size=l&figure=${figure}`}
          alt="Current Look"
          width="128"
          height="220"
        />
        <button onclick={addFigure}>Save</button>
      </li>
    {/if}

    {#each $wardrobe as look}
      <li>
        <img
          src={`https://www.habbo.com/habbo-imaging/avatarimage?size=l&figure=${look.figure}`}
          alt="Saved Look"
          width="128"
          height="220"
        />
        <button onclick={() => useFigure(look)}>Use</button>
      </li>
    {/each}
  </ul>
</main>
