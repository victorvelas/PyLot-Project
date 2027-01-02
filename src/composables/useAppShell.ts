import { inject, provide, ref, type InjectionKey, type Ref } from "vue";

export interface AppShellContext {
  desktopCollapsed: Ref<boolean>;
  mobileOpen: Ref<boolean>;
  toggleDesktopCollapsed: () => void;
  openMobileNav: () => void;
  closeMobileNav: () => void;
}

export const APP_SHELL_KEY: InjectionKey<AppShellContext> = Symbol("app-shell");

export function provideAppShell(): AppShellContext {
  const desktopCollapsed = ref(false);
  const mobileOpen = ref(false);

  const context: AppShellContext = {
    desktopCollapsed,
    mobileOpen,
    toggleDesktopCollapsed: () => {
      desktopCollapsed.value = !desktopCollapsed.value;
    },
    openMobileNav: () => {
      mobileOpen.value = true;
    },
    closeMobileNav: () => {
      mobileOpen.value = false;
    },
  };

  provide(APP_SHELL_KEY, context);
  return context;
}

export function useAppShell(): AppShellContext {
  const context = inject(APP_SHELL_KEY, null);
  if (!context) {
    throw new Error("useAppShell must be used within an AppShell provider.");
  }
  return context;
}
