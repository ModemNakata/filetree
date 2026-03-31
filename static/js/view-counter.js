// View counter script - increases view count when page loads
(async () => {
    try {
        // Get the directory UUID from the body data attribute
        const dirUuid = document.body.getAttribute('data-dir-uuid');
        
        if (!dirUuid) {
            console.warn('No directory UUID found, skipping view count request');
            return;
        }

        // Make a non-blocking request to increment the view count
        const response = await fetch('/api/views_counter', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ dir_uuid: dirUuid })
        });

        if (response.ok) {
            const data = await response.json();
            
            // Only increment the view count if the backend actually incremented it
            if (data.incremented) {
                // Find the views count element and increment it
                const viewsCountElement = document.querySelector('.views-count');
                if (viewsCountElement) {
                    // Extract current count, increment, and update
                    const currentText = viewsCountElement.textContent;
                    const currentCount = parseInt(currentText.match(/\d+/)?.[0]) || 0;
                    viewsCountElement.textContent = `${currentCount + 1} views`;
                }
            }
        } else {
            console.warn('Failed to increment view count:', response.status);
        }
    } catch (error) {
        console.error('Error in view counter script:', error);
    }
})();