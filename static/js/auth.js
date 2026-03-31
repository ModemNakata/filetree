// In static/js/auth.js

// A helper function to get a specific cookie by name
function getCookie(name) {
    const value = `; ${document.cookie}`;
    const parts = value.split(`; ${name}=`);
    if (parts.length === 2) return parts.pop().split(';').shift();
}

// An Immediately Invoked Function Expression (IIFE) to run on page load
(async function() {
    // Check for the public-facing indicator cookie
    const sessionIndicator = getCookie('fit-session-present');

    const accountLinkContainer = document.getElementById('account-link-container');

    if (!sessionIndicator) {
        // console.log("Session cookie not found. Requesting a new one...");
        try {
            // Make a request to a new API endpoint to get a session
            const response = await fetch('/api/auth/session', {
                method: 'POST',
            });

            if (response.ok) {
                // console.log("New session cookie acquired.");
                if (accountLinkContainer) {
                    accountLinkContainer.style.display = 'block';
                }
                // The browser automatically handles the 'Set-Cookie' header from the response.
            } else {
                // console.error("Failed to acquire session cookie.");
            }
        } catch (error) {
            // console.error("Error during session acquisition:", error);
        }
    } else {
        // console.log("Session cookie found. User is already identified.");
        if (accountLinkContainer) {
            accountLinkContainer.style.display = 'block';
        }
    }

    // Add logout functionality
    const logoutLink = document.getElementById('logout-link');
    if (logoutLink) {
        logoutLink.addEventListener('click', async (event) => {
            event.preventDefault(); // Prevent default link behavior

            try {
                const response = await fetch('/api/auth/logout', {
                    method: 'POST',
                });

                if (response.ok) {
                    // console.log("Logout successful. Redirecting...");
                    window.location.href = '/';
                } else {
                    // console.error("Logout failed:", response.statusText);
                    alert("Logout failed. Please try again.");
                }
            } catch (error) {
                // console.error("Error during logout:", error);
                alert("An error occurred during logout. Please try again.");
            }
        });
    }
})();
