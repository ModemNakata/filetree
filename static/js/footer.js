// Function to calculate and update days since last changelog update
function updateChangelogDaysAgo() {
    const changelogDiffContainer = document.getElementById('changelog-container-diff');
    const changelogHeader = document.getElementById('changelog-header');
    if (changelogDiffContainer && changelogHeader) {
        // The container is already hidden by default in HTML
        const lastUpdatedDateString = changelogHeader.dataset.lastUpdatedDate;
        if (lastUpdatedDateString) {
            const lastUpdatedDate = new Date(lastUpdatedDateString);
            const today = new Date();

            // Set both dates to UTC midnight to avoid timezone issues affecting day count
            lastUpdatedDate.setUTCHours(0, 0, 0, 0);
            today.setUTCHours(0, 0, 0, 0);

            const timeDifference = today.getTime() - lastUpdatedDate.getTime();
            const daysDifference = Math.floor(timeDifference / (1000 * 60 * 60 * 24));
            const dayText = daysDifference === 1 ? 'day' : 'days';

            const daysAgoPlaceholder = document.getElementById('days-ago-placeholder');
            const dayUnitPlaceholder = document.getElementById('day-unit-placeholder'); // Assuming a placeholder for 'day'/'days'
            if (daysAgoPlaceholder) {
                daysAgoPlaceholder.textContent = daysDifference;
            }
            if (dayUnitPlaceholder) {
                dayUnitPlaceholder.textContent = dayText;
            }
            // Show the changelog container after calculation
            changelogDiffContainer.style.display = '';
        } else {
            // If no valid date, ensure the changelog container remains hidden
            changelogDiffContainer.style.display = 'none';
        }
    }
}

// Function to handle display of usage stats
async function handleUsageStatsDisplay() {
    const usageStatsContainer = document.getElementById('usage-stats-container');
    if (usageStatsContainer) {
        try {
            const response = await fetch('/stats');
            if (!response.ok) {
                throw new Error(`HTTP error! status: ${response.status}`);
            }
            const stats = await response.json();

            // Populate total stats (backend provides formatted strings)
            document.getElementById('total-directories').textContent = stats.total.directories;
            document.getElementById('total-files').textContent = stats.total.files;
            document.getElementById('total-storage').textContent = stats.total.storage_used;
            document.getElementById('total-users').textContent = stats.total.users;
            document.getElementById('total-views').textContent = stats.total.views;
            document.getElementById('total-registered-users').textContent = stats.total.registered_users;

            // Populate daily change stats (backend provides formatted strings)
            document.getElementById('daily-directories-change').textContent = stats.daily_change.directories;
            document.getElementById('daily-files-change').textContent = stats.daily_change.files;
            document.getElementById('daily-storage-change').textContent = stats.daily_change.storage_used;
            document.getElementById('daily-users-change').textContent = stats.daily_change.users;
            document.getElementById('daily-registered-users-change').textContent = stats.daily_change.registered_users;
            document.getElementById('daily-views-change').textContent = stats.daily_change.views;

            usageStatsContainer.style.display = ''; // Make visible after data is loaded
        } catch (error) {
            console.error("Failed to fetch usage stats:", error);
            // Optionally, keep the container hidden or show a message
            usageStatsContainer.style.display = 'none';
        }
    }
}

// Run the function when the DOM is fully loaded
document.addEventListener('DOMContentLoaded', () => {
    handleUsageStatsDisplay();
    updateChangelogDaysAgo();
});
