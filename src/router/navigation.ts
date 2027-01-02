import type { RouteRecordNormalized } from "vue-router";

export interface NavigationItem {
  name: string;
  to: string;
  label: string;
  icon: string;
}

export function getNavigationItems(routes: readonly RouteRecordNormalized[]): NavigationItem[] {
  return routes
    .flatMap((route) => {
      const { inMenu, navLabel, navIcon, navOrder } = route.meta;
      if (!inMenu || !navLabel || !navIcon || typeof route.name !== "string") {
        return [];
      }
      return [
        {
          name: route.name,
          to: route.path,
          label: navLabel,
          icon: navIcon,
          order: navOrder ?? 0,
        },
      ];
    })
    .sort((a, b) => a.order - b.order)
    .map(({ name, to, label, icon }) => ({ name, to, label, icon }));
}
