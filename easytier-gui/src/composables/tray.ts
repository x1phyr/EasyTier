import { invoke } from '@tauri-apps/api/core'
import { Menu, MenuItem, PredefinedMenuItem } from '@tauri-apps/api/menu'
import { TrayIcon } from '@tauri-apps/api/tray'
import { type } from '@tauri-apps/plugin-os'
import pkg from '~/../package.json'

const DEFAULT_TRAY_NAME = 'main'

function isMacOS() {
  try {
    return type() === 'macos'
  }
  catch {
    return false
  }
}

function baseTooltip(extra?: string) {
  return extra ? `EasyTier\n${pkg.version}\n${extra}` : `EasyTier\n${pkg.version}`
}

async function applyTrayChrome(tray: TrayIcon, tooltip: string) {
  await tray.setTooltip(tooltip)
  // macOS menu bar should stay icon-only; multi-line setTitle renders as status text.
  if (isMacOS())
    await tray.setTitle('')
  else
    await tray.setTitle(tooltip)
}

async function toggleVisibility() {
  await invoke('toggle_main_window')
}

export async function useTray(init: boolean = false) {
  let tray
  try {
    tray = await TrayIcon.getById(DEFAULT_TRAY_NAME)
    if (!tray) {
      tray = await TrayIcon.new({
        tooltip: baseTooltip(),
        title: isMacOS() ? '' : baseTooltip(),
        id: DEFAULT_TRAY_NAME,
        menu: await Menu.new({
          id: 'main',
          items: await generateMenuItem(),
        }),
        action: async () => {
          toggleVisibility()
        },
      })
    }
  }
  catch (error) {
    console.warn('Error while creating tray icon:', error)
    return null
  }

  if (init) {
    await applyTrayChrome(tray, baseTooltip())
    tray.setMenuOnLeftClick(false)
    tray.setMenu(await Menu.new({
      id: 'main',
      items: await generateMenuItem(),
    }))
  }

  return tray
}

export async function generateMenuItem() {
  return [
    await MenuItemShow('Show / Hide'),
    await PredefinedMenuItem.new({ item: 'Separator' }),
    await MenuItemExit('Exit'),
  ]
}

export async function MenuItemExit(text: string) {
  return await PredefinedMenuItem.new({
    text,
    item: 'Quit',
  })
}

export async function MenuItemShow(text: string) {
  return await MenuItem.new({
    id: 'show',
    text,
    action: async () => {
      await toggleVisibility()
    },
  })
}

export async function MenuItemDock(text: string, visible: boolean) {
  return await MenuItem.new({
    id: 'dock',
    text,
    action: async () => {
      await invoke('set_dock_visibility', { visible })
    },
  })
}

export async function MenuItemLightweight(text: string, enter: boolean) {
  return await MenuItem.new({
    id: enter ? 'lw_enter' : 'lw_show',
    text,
    action: async () => {
      if (enter)
        await invoke('entry_lightweight_mode_cmd')
      else
        await invoke('exit_lightweight_mode_cmd')
    },
  })
}

export async function setTrayMenu(items: (MenuItem | PredefinedMenuItem)[] | undefined = undefined) {
  const tray = await useTray()
  if (!tray)
    return
  const menu = await Menu.new({
    id: 'main',
    items: items || await generateMenuItem(),
  })
  tray.setMenu(menu)
}

export async function setTrayRunState(isRunning: boolean = false) {
  const tray = await useTray()
  if (!tray)
    return
  tray.setIcon(isRunning ? 'icons/icon-inactive.ico' : 'icons/icon.ico')
}

export async function setTrayTooltip(tooltip: string) {
  if (tooltip) {
    const tray = await useTray()
    if (!tray)
      return
    await applyTrayChrome(tray, baseTooltip(tooltip))
  }
}
