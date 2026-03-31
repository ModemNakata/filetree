document.addEventListener('DOMContentLoaded', () => {
    const fileContainer = document.getElementById('file-container');
    const loadingIndicator = document.getElementById('loading');
    const dirUuid = document.body.getAttribute('data-dir-uuid');

    let allFiles = [];
    let loadedFilesCount = 0;
    const batchSize = 10;
    let isLoading = false;

    const retryLoad = (file, mediaElement, url) => {
        let retryCount = parseInt(mediaElement.dataset.retryCount || 0, 10);
        retryCount++;
        mediaElement.dataset.retryCount = retryCount;

        const fileItem = mediaElement.closest('.file-item');
        const placeholder = fileItem?.querySelector('.media-placeholder');
        let errorMsg = fileItem?.querySelector('.media-error-temp');

        if (retryCount >= 3) {
            const downloadButton = document.createElement('a');
            downloadButton.href = url;
            downloadButton.className = 'download-button';

            let fileName = file.name;
            if (fileName.length > 30) {
                fileName = fileName.substring(0, 25) + '...';
            }
            downloadButton.textContent = `Direct link: ${fileName}`;
            downloadButton.download = file.name;

            const errorContainer = document.createElement('div');
            errorContainer.className = 'media-error-final';
            errorContainer.innerHTML = '<p>Failed to display media.</p>';
            errorContainer.appendChild(downloadButton);

            const container = placeholder || mediaElement.parentElement;
            if(container) {
                const mediaWrapper = container.closest('.media-wrapper');
                if(mediaWrapper) {
                    mediaWrapper.innerHTML = '';
                    mediaWrapper.appendChild(errorContainer);
                }
            }
            return;
        }

        if (!errorMsg) {
            errorMsg = document.createElement('div');
            errorMsg.className = 'media-error-temp';
            if (placeholder) {
                placeholder.replaceWith(errorMsg);
            } else {
                mediaElement.replaceWith(errorMsg);
            }
        }
        errorMsg.textContent = `Failed to load, retrying... (Attempt ${retryCount}/3)`;

        setTimeout(() => {
            const newMedia = mediaElement.cloneNode(true);
            newMedia.src = url;
            newMedia.style.display = 'none';
            newMedia.dataset.retryCount = retryCount;

            errorMsg.replaceWith(newMedia);

            newMedia.onload = () => {
                newMedia.style.display = 'block';
            };
            newMedia.onerror = () => retryLoad(file, newMedia, url);

            if (newMedia.tagName !== 'IMG') {
                newMedia.load();
            }
        }, 2000 * retryCount);
    };

    const createFileElement = (file, url) => {
        const fileItem = document.createElement('div');
        fileItem.className = 'file-item';

        if (!url) {
            let fileName = file.name;
            if (fileName.length > 30) {
                fileName = fileName.substring(0, 25) + '...';
            }
            const downloadButton = document.createElement('a');
            downloadButton.href = '#';
            downloadButton.className = 'download-button';
            downloadButton.textContent = `Direct link: ${fileName}`;
            downloadButton.download = file.name;
            downloadButton.onclick = (e) => {
                e.preventDefault();
                // Here you could add logic to try and get a new URL
                alert("Could not get a download url, please refresh the page and try again");
            };

            const errorContainer = document.createElement('div');
            errorContainer.className = 'media-error-final';
            errorContainer.innerHTML = '<p>Failed to get download link.</p>';
            errorContainer.appendChild(downloadButton);

            fileItem.appendChild(errorContainer);
            return fileItem;
        }

        let innerHtml = '';
        if (file.file_type === 'image' || file.file_type === 'video' || file.file_type === 'audio') {
            innerHtml = `<div class="media-wrapper"><div class="file-header"><p title="${file.name}">${file.name}</p></div>`;
            innerHtml += `<div class="media-placeholder" data-media-id="${file.name}">
                <div class="spinner"></div>
            </div>`;
            if (file.file_type === 'image') {
                innerHtml += `<img src="${url}" class="media-element" style="display: none;" alt="${file.name}">`;
            } else if (file.file_type === 'video') {
                innerHtml += `<video loop muted controls preload="auto" playsinline class="media-element" style="display: none;"></video>`;
            } else { // audio
                innerHtml += `<audio controls preload="auto" class="media-element" style="display: none;"></audio>`;
            }
            innerHtml += `</div>`;
        } else {
            innerHtml = `
                <div class="download-item">
                    <div class="file-header"><p>${file.name}</p></div>
                    <a href="${url}" download="${file.name}" class="download-button">Download ${file.formatted_size}</a>
                </div>`;
        }
        fileItem.innerHTML = innerHtml;

        const mediaElement = fileItem.querySelector('img, video, audio');
        if (mediaElement) {
            mediaElement.dataset.retryCount = 0;
            const placeholder = fileItem.querySelector('.media-placeholder');

            const onMediaReady = () => {
                if (placeholder) placeholder.style.display = 'none';
                mediaElement.style.display = 'block';

                // Set initial max-height based on viewport height (leave some room for UI)
                // Only for images and videos, not audio. Disabled on mobile (screens < 768px)
                if ((mediaElement.tagName === 'IMG' || mediaElement.tagName === 'VIDEO') && window.innerWidth >= 768) {
                    // const maxMediaHeight = window.innerHeight * 1.5;
                    const maxMediaHeight = window.innerHeight;
                    mediaElement.style.maxHeight = `${maxMediaHeight}px`;
                }
            };

            if (mediaElement.tagName === 'IMG') {
                mediaElement.addEventListener('load', onMediaReady);
            } else { // VIDEO or AUDIO
                mediaElement.addEventListener('loadeddata', onMediaReady);
                mediaElement.addEventListener('playing', onMediaReady);
                mediaElement.addEventListener('canplaythrough', onMediaReady);
            }

            mediaElement.onerror = () => {
                retryLoad(file, mediaElement, url);
            };

            // Delay setting src and loading for video/audio to prevent race conditions
            if (mediaElement.tagName !== 'IMG') {
                setTimeout(() => {
                    mediaElement.src = url;
                    mediaElement.load();
                }, 100);
            } else {
                mediaElement.src = url;
            }
        }

        return fileItem;
    };

    const loadMoreFiles = async () => {
        if (isLoading || (loadedFilesCount > 0 && loadedFilesCount >= allFiles.length)) {
            return;
        }
        isLoading = true;
        loadingIndicator.style.display = 'block';

        const batch = allFiles.slice(loadedFilesCount, loadedFilesCount + batchSize);
        const paths = batch.map(file => `${dirUuid}/${encodeURIComponent(file.name)}`);

        try {
            const response = await fetch('/api/batch-presign', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ paths })
            });
            if (!response.ok) throw new Error(`HTTP error! status: ${response.status}`);
            const data = await response.json();
            const urls = data.urls;

            batch.forEach((file, index) => {
                const fileElement = createFileElement(file, urls[index]);
                fileContainer.appendChild(fileElement);
            });

            loadedFilesCount += batch.length;

            if (loadedFilesCount >= allFiles.length) {
                loadingIndicator.textContent = 'Loaded.';
                loadingIndicator.style.display = 'block';
                window.removeEventListener('scroll', handleScroll); // No more scrolling needed
            }

        } catch (error) {
            console.error('Error fetching presigned URLs:', error);
        } finally {
            isLoading = false;
            if (loadedFilesCount < allFiles.length) {
                loadingIndicator.style.display = 'none';
            }
        }
    };

    const handleScroll = () => {
        // Load when 1000px from the bottom
        if (window.innerHeight + window.scrollY >= document.body.offsetHeight - 1000) {
            loadMoreFiles();
        }
    };

    const init = async () => {
        try {
            const response = await fetch(`/api/files/${dirUuid}`);
            if (!response.ok) throw new Error(`HTTP error! status: ${response.status}`);
            allFiles = await response.json();
            if (allFiles.length === 0) {
                loadingIndicator.textContent = 'No files found.';
                loadingIndicator.style.display = 'block';
                return;
            }
            loadMoreFiles(); // Load initial batch
            window.addEventListener('scroll', handleScroll);
        } catch (error) {
            console.error('Error fetching file list:', error);
            loadingIndicator.textContent = 'Failed to load files.';
            loadingIndicator.style.display = 'block';
        }
    };

    init();

    const visibilityToggle = document.getElementById('visibility-toggle');
    const shortUrlGroup = document.getElementById('short-url-group');
    const shortUrlDisplay = document.getElementById('short-url-display');
    const shortUrlToggle = document.getElementById('short-url-toggle');
    const shortUrlText = document.querySelector('.short-url-display .short-url-text');
    const copyMessage = document.getElementById('copy-message');

    if (shortUrlText) {
        const shortUrlPath = shortUrlText.dataset.shortUrl;
        if (shortUrlPath) {
            const fullShortUrl = window.location.origin + shortUrlPath;
            shortUrlText.textContent = fullShortUrl;
        }
    }

    const toggleTextPublic = document.querySelector('.toggle-text-public');
    const toggleTextPrivate = document.querySelector('.toggle-text-private');

    // For short URL toggle
    const shortUrlToggleTextEnabled = shortUrlGroup.querySelector('.toggle-text-public');
    const shortUrlToggleTextDisabled = shortUrlGroup.querySelector('.toggle-text-private');

    function copyToClipboard(text) {
        const originalText = shortUrlText.textContent;

        if (navigator.clipboard && navigator.clipboard.writeText) {
            navigator.clipboard.writeText(text).then(() => {
                shortUrlText.textContent = 'Copied!';
                setTimeout(() => {
                    shortUrlText.textContent = originalText;
                }, 1500);
            }).catch(err => {
                console.error('Failed to copy: ', err);
            });
        } else {
            // Fallback for older browsers
            const textArea = document.createElement('textarea');
            textArea.value = text;
            textArea.style.position = 'fixed'; // Avoid scrolling to bottom
            document.body.appendChild(textArea);
            textArea.focus();
            textArea.select();
            try {
                document.execCommand('copy');
                shortUrlText.textContent = 'Copied!';
                setTimeout(() => {
                    shortUrlText.textContent = originalText;
                }, 1500);
            } catch (err) {
                console.error('Fallback: Oops, unable to copy', err);
            }
            document.body.removeChild(textArea);
        }
    }

    async function toggleVisibility() {
        try {
            const response = await fetch('/api/toggle-visibility', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ dir_uuid: dirUuid })
            });
            if (!response.ok) {
                console.error('Failed to toggle visibility');
                return false;
            }
            return true;
        } catch (error) {
            console.error('Error toggling visibility:', error);
            return false;
        }
    }

    async function toggleShortUrl() {
        try {
            const response = await fetch('/api/toggle-short-url', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ dir_uuid: dirUuid })
            });
            if (!response.ok) {
                console.error('Failed to toggle short URL');
                return false;
            }
            return true;
        } catch (error) {
            console.error('Error toggling short URL:', error);
            return false;
        }
    }

    if (visibilityToggle) {
        visibilityToggle.addEventListener('change', async () => {
            const isPublic = visibilityToggle.checked;

            const success = await toggleVisibility();
            if (!success) {
                visibilityToggle.checked = !isPublic;
                return;
            }

            toggleTextPublic.style.display = isPublic ? 'inline' : 'none';
            toggleTextPrivate.style.display = isPublic ? 'none' : 'inline';

            if (isPublic) {
                shortUrlGroup.style.display = 'flex';
                if (shortUrlToggle.checked) {
                    shortUrlDisplay.style.display = 'flex';
                }
            } else {
                shortUrlGroup.style.display = 'none';
                shortUrlDisplay.style.display = 'none';
                if (shortUrlToggle.checked) {
                    shortUrlToggle.checked = false;
                    shortUrlToggle.dispatchEvent(new Event('change'));
                }
            }
        });
    }

    if (shortUrlToggle) {
        shortUrlToggle.addEventListener('change', async () => {
            const isEnabled = shortUrlToggle.checked;

            const success = await toggleShortUrl();
            if (!success) {
                shortUrlToggle.checked = !isEnabled;
                return;
            }

            shortUrlToggleTextEnabled.style.display = isEnabled ? 'inline' : 'none';
            shortUrlToggleTextDisabled.style.display = isEnabled ? 'none' : 'inline';

            if (isEnabled) {
                shortUrlDisplay.style.display = 'flex';
            } else {
                shortUrlDisplay.style.display = 'none';
            }
        });
        // Set initial state for short URL text
        const isEnabled = shortUrlToggle.checked;
        shortUrlToggleTextEnabled.style.display = isEnabled ? 'inline' : 'none';
        shortUrlToggleTextDisabled.style.display = isEnabled ? 'none' : 'inline';
    }

    if (shortUrlText) {
        shortUrlText.addEventListener('click', () => {
            copyToClipboard(shortUrlText.textContent);
        });
    }

    const reportAbuseButton = document.getElementById('report-abuse-button');
    if (reportAbuseButton) {
        reportAbuseButton.addEventListener('click', async (event) => {
            event.preventDefault(); // Prevent default link behavior
            const confirmed = confirm('Are you sure you want to report this content for abuse?');
            if (!confirmed) return;

            try {
                const response = await fetch('/api/report_abuse', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ dir_uuid: dirUuid })
                });

                if (response.ok) {
                    alert('Abuse report submitted successfully.');
                } else {
                    alert('Failed to submit abuse report.');
                }
            } catch (error) {
                console.error('Error submitting abuse report:', error);
                alert('Error submitting abuse report.');
            }
        });
    }

    const deleteButton = document.getElementById('delete-button');
    if (deleteButton) {
        deleteButton.addEventListener('click', async () => {
            const confirmed = confirm('Are you sure you want to delete this directory and all related files? This action cannot be undone.');
            if (!confirmed) return;

            try {
                const response = await fetch('/api/delete-item', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ dir_uuid: dirUuid })
                });
                if (!response.ok) {
                    alert('Failed to delete directory');
                    return;
                }
                alert('Directory deleted successfully');
                window.location.href = '/account';
            } catch (error) {
                console.error('Error deleting directory:', error);
                alert('Error deleting directory');
            }
        });
    }
});


// add handling bad responses from s3, such as 404/403,
// if displaying direct link isn't an option
