// Template for rendering uploaded items.
const uploadedItemTemplate = `
<div class="uploaded-item">
    <div class="item-details">
        <div class="item-details-top-row">
            <div class="item-detail item-date"><span>{{ created_at }}</span></div>
            <div class="item-detail item-meta">
                <span>{{ file_count }} Files / {{ file_size_mb_formatted }} MB</span>
            </div>
        </div>
        <div class="item-detail item-files"><span>{{ file_names }}</span></div>
        <div class="item-details-bottom-row">
            <div class="item-detail item-url">
                <a href="/view/{{ dir_uuid }}" target="_blank">/view/{{ dir_uuid }}</a>
            </div>
            <!-- <div class="item-detail item-views"><span>150 Views</span></div> -->
        </div>
    </div>
</div>
`;

async function fetchAndRenderUploadedItems() {
    const loadingSpinner = document.querySelector('#loading-spinner');
    const uploadedItemsList = document.querySelector('#uploaded-items-list');

    if (loadingSpinner) {
        loadingSpinner.style.display = 'block'; // Show spinner
    }

    try {
        const response = await fetch('/api/my_uploads');
        if (!response.ok) {
            if (response.status === 401 || response.status === 403) {
                // Not logged in or unauthorized, handle accordingly (e.g., redirect to login)
                console.log('User not logged in or unauthorized to view uploads.');
                // uploadedItemsList is already defined at the top
                if (uploadedItemsList) {
                    uploadedItemsList.innerHTML = '<p>Please log in to view your uploads.</p>';
                }
                return;
            }
            throw new Error(`HTTP error! status: ${response.status}`);
        }
        const items = await response.json();
        // uploadedItemsList is already defined at the top

        if (uploadedItemsList) {
            uploadedItemsList.innerHTML = ''; // Clear existing content
            if (items.length === 0) {
                uploadedItemsList.innerHTML = '<p>Nothing here yet.</p>';
                return;
            }

            items.forEach(item => {
                let html = uploadedItemTemplate;
                for (const key in item) {
                    html = html.replace(new RegExp(`{{ ${key} }}`, 'g'), item[key]);
                }
                uploadedItemsList.insertAdjacentHTML('beforeend', html);
            });
        }
    } catch (error) {
        console.error('Error fetching uploaded items:', error);
        // uploadedItemsList is already defined at the top
        if (uploadedItemsList) {
            uploadedItemsList.innerHTML = '<p>Error loading uploaded items. Please try again later.</p>';
        }
    } finally {
        if (loadingSpinner) {
            loadingSpinner.style.display = 'none'; // Hide spinner
        }
    }
}

// Call the function when the DOM is fully loaded
document.addEventListener('DOMContentLoaded', fetchAndRenderUploadedItems);

// Logout functionality
document.getElementById('logout-link')?.addEventListener('click', async (event) => {
    event.preventDefault();
    try {
        const response = await fetch('/api/auth/logout', { method: 'POST' });
        if (response.ok) {
            window.location.href = '/'; // Redirect to home or login page
        } else {
            console.error('Logout failed:', response.statusText);
            alert('Logout failed. Please try again.');
        }
    } catch (error) {
        console.error('Error during logout:', error);
        alert('An error occurred during logout.');
    }
});
