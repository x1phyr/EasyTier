/**
 * UI density profile — orthogonal to control Mode (normal/service/remote).
 * 'light' = menubar-friendly compact connect UI
 * 'full'  = existing RemoteManagement console
 */
export type UiProfile = 'full' | 'light'

const STORAGE_KEY = 'ui_profile'

export function saveUiProfile(profile: UiProfile) {
  localStorage.setItem(STORAGE_KEY, profile)
}

export function loadUiProfile(): UiProfile {
  const v = localStorage.getItem(STORAGE_KEY)
  if (v === 'light' || v === 'full')
    return v
  return 'full'
}

export function isLightProfile(profile: UiProfile = loadUiProfile()) {
  return profile === 'light'
}
