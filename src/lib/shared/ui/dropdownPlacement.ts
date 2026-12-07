export function getDropdownPlacement(anchor: HTMLElement) {
  const box = anchor.getBoundingClientRect();
  const viewport = anchor.closest(".app-screen")?.getBoundingClientRect();
  const above = box.top - (viewport?.top ?? 0);
  const below = (viewport?.bottom ?? window.innerHeight) - box.bottom;
  const upward = below < 170 && above > below;
  return { upward, space: Math.max(80, Math.floor((upward ? above : below) - 8)) };
}
