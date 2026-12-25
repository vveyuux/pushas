import '@fontsource/prompt/400.css'
import '@fontsource/prompt/500.css'
import '@fontsource/prompt/600.css'
import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import { start } from './theme.svelte'

// The macOS title bar is transparent, so the layout leaves room for the window buttons.
if (navigator.userAgent.includes('Mac')) document.documentElement.classList.add('mac')

start()
mount(App, { target: document.getElementById('app')! })
