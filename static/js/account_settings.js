document.addEventListener('DOMContentLoaded', () => {
    const settingsButton = document.querySelector('.settings-button');

    const modal = document.createElement('div');
    modal.id = 'settings-modal';
    modal.className = 'modal';
    modal.style.display = 'none'; // Ensure it's hidden initially
    modal.innerHTML = `
        <div class="modal-content">
            <span class="close-button">&times;</span>
            <div class="settings-section">
                <h3>Change Username</h3>
                <form id="change-username-form">
                    <label for="new-username">New Username:</label>
                    <input type="text" id="new-username" name="newUsername" required>
                    <label for="current-password-username">Current Password:</label>
                    <input type="password" id="current-password-username" name="currentPassword" required>
                    <button type="submit">Change Username</button>
                    <p id="username-message" class="message"></p>
                </form>
            </div>

            <div class="settings-section">
                <h3>Change Password</h3>
                <form id="change-password-form">
                    <label for="old-password">Old Password:</label>
                    <input type="password" id="old-password" name="oldPassword" required>
                    <label for="new-password">New Password:</label>
                    <input type="password" id="new-password" name="newPassword" required>
                    <label for="confirm-new-password">Confirm New Password:</label>
                    <input type="password" id="confirm-new-password" name="confirmNewPassword" required>
                    <button type="submit">Change Password</button>
                    <p id="password-message" class="message"></p>
                </form>
            </div>
        </div>
    `;
    document.body.appendChild(modal);

    const changeUsernameForm = modal.querySelector('#change-username-form');
    const changePasswordForm = modal.querySelector('#change-password-form');
    const usernameMessage = modal.querySelector('#username-message');
    const passwordMessage = modal.querySelector('#password-message');

    function showLoading(button, loadingText = 'Loading...') {
        button.dataset.originalText = button.innerHTML;
        button.disabled = true;
        button.innerHTML = `<span class="button-spinner"></span> ${loadingText}`;
        const spinner = button.querySelector('.button-spinner');
        if (spinner) {
            spinner.style.display = 'inline-block';
        }
    }

    function hideLoading(button) {
        button.disabled = false;
        button.innerHTML = button.dataset.originalText;
        delete button.dataset.originalText;
    }

    settingsButton.addEventListener('click', () => {
        modal.style.display = 'flex';
    });

    // Close button functionality
    const closeButton = modal.querySelector('.close-button');
    closeButton.addEventListener('click', () => {
        modal.style.display = 'none';
        clearMessages();
    });

    window.addEventListener('click', (event) => {
        if (event.target === modal) {
            modal.style.display = 'none';
            clearMessages();
        }
    });

    function clearMessages() {
        usernameMessage.textContent = '';
        usernameMessage.classList.remove('success', 'error');
        passwordMessage.textContent = '';
        passwordMessage.classList.remove('success', 'error');
    }

    changeUsernameForm.addEventListener('submit', async (event) => {
        event.preventDefault();
        const submitButton = changeUsernameForm.querySelector('button[type="submit"]');
        showLoading(submitButton, 'Changing...');
        usernameMessage.textContent = '';
        usernameMessage.classList.remove('success', 'error');

        const newUsername = changeUsernameForm.elements['newUsername'].value;
        const currentPassword = changeUsernameForm.elements['currentPassword'].value;

        try {
            const response = await fetch('/api/user/change-username', { // Placeholder API endpoint
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ newUsername, currentPassword }),
            });

            const data = await response.json();

            if (response.ok) {
                usernameMessage.textContent = data.message || 'Username changed successfully!';
                usernameMessage.classList.add('success');
                
                // Update the username in the UI without refreshing the page
                const contentUsernameElement = document.querySelector('.content-username');
                if (contentUsernameElement && data.new_username) {
                    contentUsernameElement.textContent = data.new_username;
                }
                
                // Clear the form
                changeUsernameForm.reset();
            } else {
                usernameMessage.textContent = data.message || 'Failed to change username.';
                usernameMessage.classList.add('error');
            }
        } catch (error) {
            console.error('Error changing username:', error);
            usernameMessage.textContent = 'An unexpected error occurred. Please try again.';
            usernameMessage.classList.add('error');
        } finally {
            hideLoading(submitButton);
        }
    });

    changePasswordForm.addEventListener('submit', async (event) => {
        event.preventDefault();
        const submitButton = changePasswordForm.querySelector('button[type="submit"]');
        showLoading(submitButton, 'Changing...');
        passwordMessage.textContent = '';
        passwordMessage.classList.remove('success', 'error');

        const oldPassword = changePasswordForm.elements['oldPassword'].value;
        const newPassword = changePasswordForm.elements['newPassword'].value;
        const confirmNewPassword = changePasswordForm.elements['confirmNewPassword'].value;

        if (newPassword !== confirmNewPassword) {
            passwordMessage.textContent = 'New password and confirmation do not match.';
            passwordMessage.classList.add('error');
            hideLoading(submitButton);
            return;
        }

        try {
            const response = await fetch('/api/user/change-password', { // Placeholder API endpoint
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({ oldPassword, newPassword }),
            });

            const data = await response.json();

            if (response.ok) {
                passwordMessage.textContent = data.message || 'Password changed successfully!';
                passwordMessage.classList.add('success');
                // Optionally log out user or prompt for re-login
                // For now, just clear the form
                changePasswordForm.reset();
            } else {
                passwordMessage.textContent = data.message || 'Failed to change password.';
                passwordMessage.classList.add('error');
            }
        } catch (error) {
            console.error('Error changing password:', error);
            passwordMessage.textContent = 'An unexpected error occurred. Please try again.';
            passwordMessage.classList.add('error');
        } finally {
            hideLoading(submitButton);
        }
    });
});
