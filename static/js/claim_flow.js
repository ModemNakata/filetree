document.addEventListener('DOMContentLoaded', () => {
        const claimButton = document.querySelector('.claim-button');
        const modal = document.createElement('div');
        modal.id = 'claim-modal';
        modal.className = 'modal';
            modal.innerHTML = `
                <div class="modal-content">
                    <span class="close-button">&times;</span>
                    <div class="tabs">
                        <button class="tab-button active" data-tab="claim-tab">Register Account</button>
                        <button class="tab-button" data-tab="login-tab">Login</button>
                    </div>
                    <div id="claim-tab" class="tab-content active">
                    <p class="claim-notice claim-notice-modal">Secure your guest account by setting a username and password.</p>
                    <form id="claim-form">
                        <div class="form-group">
                            <label for="claim-username">Username:</label>
                            <input type="text" id="claim-username" name="username" required>
                        </div>
                        <div class="form-group">
                            <label for="claim-password">Password:</label>
                            <input type="password" id="claim-password" name="password" required>
                        </div>
                        <button type="submit">Register</button>
                        <p class="error-message" id="claim-error"></p>
                    </form>
                </div>
                <div id="login-tab" class="tab-content">
                    <form id="login-form">
                        <div class="form-group">
                            <label for="login-username">Username:</label>
                            <input type="text" id="login-username" name="username" required>
                        </div>
                        <div class="form-group">
                            <label for="login-password">Password:</label>
                            <input type="password" id="login-password" name="password" required>
                        </div>
                        <button type="submit">Login</button>
                        <p class="error-message" id="login-error"></p>
                    </form>
                </div>
            </div>
        `;
            document.body.appendChild(modal);

            const tabButtons = modal.querySelectorAll('.tab-button');
            const tabContents = modal.querySelectorAll('.tab-content');
            const claimError = modal.querySelector('#claim-error');
            const loginError = modal.querySelector('#login-error');

            claimButton.addEventListener('click', () => {
                modal.style.display = 'flex';
            });

            // Close button functionality
            const closeButton = modal.querySelector('.close-button');
            closeButton.addEventListener('click', () => {
                modal.style.display = 'none';
                clearErrors();
            });

            window.addEventListener('click', (event) => {
                if (event.target === modal) {
                    modal.style.display = 'none';
                    clearErrors();
                }
            });
        tabButtons.forEach(button => {
            button.addEventListener('click', () => {
                tabButtons.forEach(btn => btn.classList.remove('active'));
                tabContents.forEach(content => content.classList.remove('active'));

                button.classList.add('active');
                document.getElementById(button.dataset.tab).classList.add('active');
                clearErrors();
            });
        });

        // Helper functions for loading state
        function showLoading(button, loadingText = 'Loading...') {
            button.dataset.originalText = button.innerHTML; // Store original HTML
            button.disabled = true;
            button.innerHTML = `<span class="button-spinner"></span> ${loadingText}`;
            button.querySelector('.button-spinner').style.display = 'inline-block';
        }

        function hideLoading(button) {
            button.disabled = false;
            button.innerHTML = button.dataset.originalText; // Restore original HTML
            // Clear originalText from dataset
            delete button.dataset.originalText;
        }

        modal.addEventListener('submit', async (event) => {
            event.preventDefault(); // Always prevent default for any form submission within the modal
            const form = event.target;
            const submitButton = form.querySelector('button[type="submit"]'); // Get the submit button for the current form

                            if (form.id === 'claim-form') {
                                showLoading(submitButton, 'Registering...');

                                const username = form.elements['username'].value;
                                const password = form.elements['password'].value;
                                claimError.textContent = ''; // Clear previous error messages

                                try {
                                    const response = await fetch('/api/auth/claim', {
                                        method: 'POST',
                                        headers: {
                                            'Content-Type': 'application/json',
                                        },
                                        body: JSON.stringify({ username, password }),
                                    });

                                    const data = await response.json();

                                    if (response.ok) {
                                        // alert(data.message || 'Account successfully registered!');
                                        modal.style.display = 'none';
                                        window.location.reload(); // Reload to reflect changes
                                    } else {
                                        claimError.textContent = data.message || 'Registration failed.';
                                    }
                                } catch (error) {
                                    console.error('Error claiming account:', error);
                                    claimError.textContent = 'An unexpected error occurred. Please try again.';
                                } finally {
                                    hideLoading(submitButton); // Ensure button is re-enabled
                                }

                            } else if (form.id === 'login-form') {
                                showLoading(submitButton, 'Logging in...');

                                const username = form.elements['username'].value;
                                const password = form.elements['password'].value;
                                loginError.textContent = ''; // Clear previous error messages

                                try {
                                    const response = await fetch('/api/auth/login', {
                                        method: 'POST',
                                        headers: {
                                            'Content-Type': 'application/json',
                                        },
                                        body: JSON.stringify({ username, password }),
                                    });

                                    const data = await response.json();

                                    if (response.ok) {
                                        // alert(data.message || 'Login successful!');
                                        modal.style.display = 'none';
                                        window.location.reload(); // Reload to reflect changes
                                    } else {
                                        loginError.textContent = data.message || 'Login failed.';
                                    }
                                } catch (error) {
                                    console.error('Error logging in:', error);
                                    loginError.textContent = 'An unexpected error occurred. Please try again.';
                                } finally {
                                    hideLoading(submitButton); // Ensure button is re-enabled
                                }
                            }
                        });
    function clearErrors() {
        claimError.textContent = '';
        loginError.textContent = '';
    }
});
