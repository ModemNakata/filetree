document.addEventListener('DOMContentLoaded', function() {
    const form = document.getElementById('feedback-form');

    form.addEventListener('submit', async function(e) {
        e.preventDefault();

        const message = document.getElementById('message').value.trim();
        const feedbackType = document.getElementById('feedback-type').value;

        if (!message) {
            alert('Please enter a message');
            return;
        }

        if (!feedbackType) {
            alert('Please select a feedback type');
            return;
        }

        const submitButton = form.querySelector('.submit-button');
        const originalText = submitButton.textContent;
        submitButton.disabled = true;
        submitButton.textContent = 'Sending...';

        try {
            const response = await fetch('/api/feedback', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                },
                body: JSON.stringify({
                    message,
                    feedback_type: feedbackType,
                }),
            });

            if (response.ok) {
                submitButton.textContent = 'Sent!';
                form.reset();

                setTimeout(() => {
                    submitButton.textContent = originalText;
                    submitButton.disabled = false;
                }, 2000);
            } else {
                const errorData = await response.json();
                alert('Error: ' + (errorData.error || 'Failed to send feedback'));
                submitButton.textContent = originalText;
                submitButton.disabled = false;
            }
        } catch (error) {
            console.error('Error:', error);
            alert('Error sending feedback. Please try again.');
            submitButton.textContent = originalText;
            submitButton.disabled = false;
        }
    });
});
