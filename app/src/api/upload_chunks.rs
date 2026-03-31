/*
--- FUTURE IMPLEMENTATION: CHUNKING FOR LARGE FILES ---

For files larger than a few hundred MB, a "chunking" approach is more robust.
Instead of uploading the file in one request, it's split into smaller pieces (chunks).

1.  GENERATE A UNIQUE UPLOAD ID:
    - Before the upload begins, ask the server for a unique ID for this upload session.
    - This ID will be used to group the chunks on the server.

2.  SLICE THE FILE:
    - Use the `File.slice()` method to create chunks of a fixed size (e.g., 5-10MB).

3.  UPLOAD CHUNKS SEQUENTIALLY:
    - Create a function to upload one chunk at a time using `fetch` or `XMLHttpRequest`.
    - Include the unique upload ID and the chunk number in the request (e.g., as headers or in the URL).
    - The server saves each chunk into a temporary directory named with the unique ID.

4.  TRACK PROGRESS & RETRY:
    - After each chunk uploads successfully, update the overall progress bar.
    - If a chunk fails to upload, retry it a few times. If it keeps failing, the upload can be paused.

5.  FINALIZE THE UPLOAD:
    - After the last chunk is sent, make a final request to the server, telling it to reassemble the file.
    - The server will combine all the sorted chunks into the final, complete file.

This makes uploads resumable and more reliable over unstable connections.
*/
