import { createRouter, createWebHistory } from "vue-router";
import ProjectCreateView from "../views/ProjectCreateView.vue";
import ProjectEditView from "../views/ProjectEditView.vue";
import ProjectsView from "../views/ProjectsView.vue";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      name: "projects",
      component: ProjectsView,
    },
    {
      path: "/projects/new",
      name: "project-create",
      component: ProjectCreateView,
    },
    {
      path: "/projects/:projectId",
      name: "project-edit",
      component: ProjectEditView,
    },
    {
      path: "/:pathMatch(.*)*",
      redirect: "/",
    },
  ],
});

export default router;
