import { ref } from "vue";

export type NotificationKind = "success" | "warning" | "error";

export interface AppNotification {
  id: number;
  kind: NotificationKind;
  message: string;
}

const notifications = ref<AppNotification[]>([]);
const timers = new Map<number, number>();
let nextId = 1;

function dismiss(id: number): void {
  const timer = timers.get(id);
  if (timer !== undefined) {
    window.clearTimeout(timer);
    timers.delete(id);
  }
  notifications.value = notifications.value.filter((item) => item.id !== id);
}

function push(kind: NotificationKind, message: string): number {
  const id = nextId++;
  notifications.value = [...notifications.value, { id, kind, message }];
  const timeout = kind === "success" ? 5000 : 8000;
  timers.set(id, window.setTimeout(() => dismiss(id), timeout));
  return id;
}

export function useNotifications() {
  return {
    notifications,
    dismiss,
    notifySuccess: (message: string) => push("success", message),
    notifyWarning: (message: string) => push("warning", message),
    notifyError: (message: string) => push("error", message),
  };
}
