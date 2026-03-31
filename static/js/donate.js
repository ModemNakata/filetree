document.addEventListener('DOMContentLoaded', () => {
    // Handle copy buttons
    document.querySelectorAll('.copy-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const addressContainer = btn.parentElement;
            const address = addressContainer.querySelector('.crypto-address').dataset.address;
            const originalText = btn.textContent;

            navigator.clipboard.writeText(address).then(() => {
                btn.textContent = 'Copied!';
                btn.classList.add('copied');
                setTimeout(() => {
                    btn.textContent = originalText;
                    btn.classList.remove('copied');
                }, 1500);
            }).catch(err => {
                console.error('Failed to copy: ', err);
                btn.textContent = 'Error';
            });
        });
    });

    // Handle QR buttons
    document.querySelectorAll('.qr-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const address = btn.dataset.address;
            const qrUrl = `https://c-w.cv/api/v1/qr?size=200x200&data=${encodeURIComponent(address)}`;
            showQrModal(address, qrUrl);
        });
    });

    function showQrModal(address, qrUrl) {
        // Remove existing modal if any
        const existingModal = document.querySelector('.qr-modal-overlay');
        if (existingModal) {
            existingModal.remove();
        }

        // Create modal
        const overlay = document.createElement('div');
        overlay.className = 'qr-modal-overlay';

        const modal = document.createElement('div');
        modal.className = 'qr-modal';

        modal.innerHTML = `
            <!-- <h4>Scan to Donate</h4> --> 
            <img src="${qrUrl}" alt="QR Code">
            <!-- <br> -->
            <!-- <button class="qr-modal-close">Close</button> -->
        `;

        overlay.appendChild(modal);
        document.body.appendChild(overlay);

        // Close on button click
        // modal.querySelector('.qr-modal-close').addEventListener('click', () => {
            // overlay.remove();
        // });

        // Close on overlay click
        overlay.addEventListener('click', (e) => {
            if (e.target === overlay) {
                overlay.remove();
            }
        });

        // Close on Escape key
        const handleEscape = (e) => {
            if (e.key === 'Escape') {
                overlay.remove();
                document.removeEventListener('keydown', handleEscape);
            }
        };
        document.addEventListener('keydown', handleEscape);
    }
});
