import { createRouter, createWebHistory } from "vue-router";
import AboutView from "../views/AboutView.vue";
import ProjectCreateView from "../views/ProjectCreateView.vue";
import ProjectEditView from "../views/ProjectEditView.vue";
import ProjectsView from "../views/ProjectsView.vue";
import SettingsView from "../views/SettingsView.vue";

declare module "vue-router" {
  interface RouteMeta {
    inMenu?: boolean;
    navLabel?: string;
    navIcon?: string;
    navOrder?: number;
    activeNav?: string;
  }
}

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      name: "projects",
      component: ProjectsView,
      meta: {
        inMenu: true,
        navLabel: "My projects",
        navIcon: "lucide:folder",
        navOrder: 0,
      },
    },
    {
      path: "/projects/new",
      name: "project-create",
      component: ProjectCreateView,
      meta: { inMenu: false, activeNav: "projects" },
    },
    {
      path: "/projects/:projectId",
      name: "project-edit",
      component: ProjectEditView,
      meta: { inMenu: false, activeNav: "projects" },
    },
    {
      path: "/settings",
      name: "settings",
      component: SettingsView,
      meta: {
        inMenu: true,
        navLabel: "Settings",
        navIcon: "lucide:settings",
        navOrder: 1,
      },
    },
    {
      path: "/about",
      name: "about",
      component: AboutView,
      meta: {
        inMenu: true,
        navLabel: "About Pylot",
        navIcon: "lucide:info",
        navOrder: 2,
      },
    },
    {
      path: "/:pathMatch(.*)*",
      redirect: "/",
      meta: { inMenu: false },
    },
  ],
});

export default router;
