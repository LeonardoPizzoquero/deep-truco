import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import '@fontsource/dela-gothic-one/latin.css';
import '@fontsource-variable/archivo/wdth.css';
import './index.css';
import { App } from './App.tsx';
import { countVisits } from './visits.ts';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
countVisits();
