document.addEventListener("DOMContentLoaded", () => {
    const sidebar = document.getElementById("sidebar");
    const mainContent = document.querySelector(".main-content");
    const header = document.querySelector(".main-header");
    const toggleButtons = document.querySelectorAll("[data-toggle=\"sidebar\"]");
    const root = document.documentElement;

    if (!sidebar || !mainContent || toggleButtons.length === 0) {
        return;
    }

    const setHeaderHeight = () => {
        if (!header) {
            return;
        }
        const height = header.offsetHeight;
        root.style.setProperty("--header-height", `${height}px`);
    };

    const updateAriaExpanded = () => {
        const expanded = !sidebar.classList.contains("collapsed");
        toggleButtons.forEach((button) => {
            button.setAttribute("aria-expanded", expanded.toString());
        });
    };

    const toggleSidebar = () => {
        sidebar.classList.toggle("collapsed");
        updateAriaExpanded();
    };

    toggleButtons.forEach((button) => {
        button.addEventListener("click", (event) => {
            event.preventDefault();
            toggleSidebar();
        });
    });

    window.addEventListener("resize", setHeaderHeight);
    setHeaderHeight();
    updateAriaExpanded();
});
